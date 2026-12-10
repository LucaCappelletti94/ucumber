//! Evaluates the definitions of the table, each in terms of units defined
//! before it, into exact factors and dimensions.

use std::{borrow::Cow, collections::BTreeMap};

use lalrpop_util::ParseError;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Pow, Zero};

use crate::{
    essence::{Definition, Essence},
    grammar::{Exponent, Semantics, Sign, Token, Tokens, UnitParser},
    properties::Spelling,
};

/// A factor in the base units with the exponents of the base units and of the
/// arbitrary units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quantity {
    pub factor: BigRational,
    pub base: [i8; 7],
    pub arbitrary: BTreeMap<usize, i8>,
}

impl Quantity {
    fn number(factor: BigRational) -> Self {
        Self { factor, base: [0; 7], arbitrary: BTreeMap::new() }
    }

    fn power(self, exponent: i8) -> Option<Self> {
        let mut base = [0; 7];
        for (target, power) in base.iter_mut().zip(self.base) {
            *target = power.checked_mul(exponent)?;
        }
        let arbitrary = self
            .arbitrary
            .into_iter()
            .map(|(index, power)| Some((index, power.checked_mul(exponent)?)))
            .collect::<Option<_>>()?;
        Some(Self { factor: Pow::pow(&self.factor, exponent), base, arbitrary })
    }

    fn times(mut self, right: Self) -> Option<Self> {
        for (left, right) in self.base.iter_mut().zip(right.base) {
            *left = left.checked_add(right)?;
        }
        for (index, power) in right.arbitrary {
            let left = self.arbitrary.entry(index).or_default();
            *left = left.checked_add(power)?;
        }
        self.arbitrary.retain(|_, power| *power != 0);
        Some(Self { factor: self.factor * right.factor, ..self })
    }

    fn over(self, right: Self) -> Option<Self> {
        self.times(right.power(-1)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    Celsius,
    Fahrenheit,
    Reaumur,
    TangentTimes100,
    HomeopathicDecimal,
    HomeopathicCentesimal,
    HomeopathicMillesimal,
    HomeopathicQuintamillesimal,
    PotentialOfHydrogen,
    NaturalLogarithm,
    DecimalLogarithm,
    DecimalLogarithmTimes2,
    SquareRoot,
    BinaryLogarithm,
}

impl Function {
    /// The function the table names, with `tanTimes100` read as `100tan`.
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "Cel" => Self::Celsius,
            "degF" => Self::Fahrenheit,
            "degRe" => Self::Reaumur,
            "100tan" | "tanTimes100" => Self::TangentTimes100,
            "hpX" => Self::HomeopathicDecimal,
            "hpC" => Self::HomeopathicCentesimal,
            "hpM" => Self::HomeopathicMillesimal,
            "hpQ" => Self::HomeopathicQuintamillesimal,
            "pH" => Self::PotentialOfHydrogen,
            "ln" => Self::NaturalLogarithm,
            "lg" => Self::DecimalLogarithm,
            "lgTimes2" => Self::DecimalLogarithmTimes2,
            "sqrt" => Self::SquareRoot,
            "ld" => Self::BinaryLogarithm,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scale {
    Ratio,
    Special { function: Function, argument: Quantity },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub quantity: Quantity,
    pub scale: Scale,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ResolveError {
    #[error("`{0}` is no number")]
    Number(String),
    #[error("`{symbol}` names the unknown function `{function}`")]
    Function { symbol: String, function: String },
    #[error("`{symbol}` is defined as `{definition}`, which does not parse: {message}")]
    Syntax { symbol: String, definition: String, message: String },
    #[error("`{symbol}` is defined through `{unknown}`, which is no unit")]
    Unknown { symbol: String, unknown: String },
    #[error("`{symbol}` is defined through the special unit `{special}`")]
    Special { symbol: String, special: String },
    #[error("an exponent of `{symbol}` lies outside -127 to 127")]
    Exponent { symbol: String },
    #[error("`{symbol}` is arbitrary but defined through no arbitrary unit")]
    Arbitrary { symbol: String },
    #[error("these definitions refer to each other: {0:?}")]
    Cycle(Vec<String>),
}

/// Why a definition cannot be evaluated now.
#[derive(Debug, thiserror::Error)]
enum Blocked {
    #[error("a unit it names is not evaluated yet")]
    Pending,
    #[error("`{0}` is no unit")]
    Unknown(String),
    #[error("`{0}` is a special unit")]
    Special(String),
    #[error("an exponent lies outside -127 to 127")]
    Exponent,
}

/// Reads a positive decimal such as `6.67430e-11` exactly.
pub fn decimal(text: &str) -> Result<BigRational, ResolveError> {
    let invalid = || ResolveError::Number(text.to_owned());
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().map_err(|_| invalid())?),
        None => (text, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.is_empty() || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit())
    {
        return Err(invalid());
    }
    let digits =
        BigInt::parse_bytes(format!("{whole}{fraction}").as_bytes(), 10).ok_or_else(invalid)?;
    if digits.is_zero() {
        return Err(invalid());
    }
    let scale = i32::try_from(fraction.len())
        .ok()
        .and_then(|length| exponent.checked_sub(length))
        .ok_or_else(invalid)?;
    Ok(BigRational::from_integer(digits)
        * Pow::pow(BigRational::from_integer(BigInt::from(10)), scale))
}

struct Evaluator<'table> {
    units: &'table BTreeMap<Cow<'table, str>, Spelling>,
    prefixes: &'table [BigRational],
    resolved: &'table [Option<Resolved>],
}

impl Semantics for Evaluator<'_> {
    type Value = Quantity;
    type Error = Blocked;

    fn simple(&self, symbol: &str, exponent: Option<Exponent<'_>>) -> Result<Quantity, Blocked> {
        let spelling = self.units.get(symbol).ok_or_else(|| Blocked::Unknown(symbol.to_owned()))?;
        let resolved =
            self.resolved.get(spelling.atom).and_then(Option::as_ref).ok_or(Blocked::Pending)?;
        if resolved.scale != Scale::Ratio {
            return Err(Blocked::Special(symbol.to_owned()));
        }
        let mut quantity = resolved.quantity.clone();
        if let Some(prefix) = spelling.prefix.and_then(|prefix| self.prefixes.get(prefix)) {
            quantity.factor *= prefix;
        }
        let Some(Exponent { sign, digits }) = exponent else { return Ok(quantity) };
        let magnitude = digits.parse::<i8>().map_err(|_| Blocked::Exponent)?;
        let exponent = if sign == Sign::Minus { magnitude.checked_neg() } else { Some(magnitude) };
        exponent.and_then(|exponent| quantity.power(exponent)).ok_or(Blocked::Exponent)
    }

    fn factor(&self, digits: &str) -> Result<Quantity, Blocked> {
        let integer = BigInt::parse_bytes(digits.as_bytes(), 10)
            .ok_or_else(|| Blocked::Unknown(digits.to_owned()))?;
        Ok(Quantity::number(BigRational::from_integer(integer)))
    }

    fn unity(&self) -> Quantity {
        Quantity::number(BigRational::one())
    }

    fn parenthesized(&self, term: Quantity) -> Result<Quantity, Blocked> {
        Ok(term)
    }

    fn invert(&self, value: Quantity) -> Result<Quantity, Blocked> {
        value.power(-1).ok_or(Blocked::Exponent)
    }

    fn multiply(&self, left: Quantity, right: Quantity) -> Result<Quantity, Blocked> {
        left.times(right).ok_or(Blocked::Exponent)
    }

    fn divide(&self, left: Quantity, right: Quantity) -> Result<Quantity, Blocked> {
        left.over(right).ok_or(Blocked::Exponent)
    }
}

/// Evaluates every atom, in the order of the table.
pub fn resolve(
    essence: &Essence,
    units: &BTreeMap<Cow<'_, str>, Spelling>,
) -> Result<Vec<Resolved>, ResolveError> {
    let prefixes = essence
        .prefixes
        .iter()
        .map(|prefix| decimal(&prefix.value))
        .collect::<Result<Vec<_>, _>>()?;
    let mut resolved: Vec<Option<Resolved>> = vec![None; essence.atoms.len()];
    let mut arbitrary_dimensions = 0..;
    for (atom, slot) in essence.atoms.iter().zip(&mut resolved) {
        let fresh = match &atom.definition {
            Definition::Base { index } => {
                let mut base = [0; 7];
                if let Some(exponent) = base.get_mut(*index) {
                    *exponent = 1;
                }
                Quantity { base, ..Quantity::number(BigRational::one()) }
            }
            Definition::Ratio { value, unit } if atom.arbitrary && value == "1" && unit == "1" => {
                let arbitrary = arbitrary_dimensions
                    .next()
                    .map_or_else(BTreeMap::new, |index| BTreeMap::from([(index, 1)]));
                Quantity { arbitrary, ..Quantity::number(BigRational::one()) }
            }
            Definition::Ratio { .. } | Definition::Special { .. } => continue,
        };
        *slot = Some(Resolved { quantity: fresh, scale: Scale::Ratio });
    }
    let parser = UnitParser::new();
    loop {
        let mut progressed = false;
        let mut waiting = Vec::new();
        for (index, atom) in essence.atoms.iter().enumerate() {
            if resolved.get(index).is_some_and(Option::is_some) {
                continue;
            }
            let (value, unit) = match &atom.definition {
                Definition::Ratio { value, unit } | Definition::Special { value, unit, .. } => {
                    (value, unit)
                }
                Definition::Base { .. } => continue,
            };
            let evaluator = Evaluator { units, prefixes: &prefixes, resolved: &resolved };
            let quantity = match parser.parse(&evaluator, Tokens::new(unit)) {
                Ok(quantity) => {
                    quantity
                        .times(Quantity::number(decimal(value)?))
                        .ok_or_else(|| ResolveError::Exponent { symbol: atom.symbol.clone() })?
                }
                Err(ParseError::User { error: Blocked::Pending }) => {
                    waiting.push(atom.symbol.clone());
                    continue;
                }
                Err(error) => return Err(blocked(&atom.symbol, unit, error)),
            };
            if atom.arbitrary && quantity.arbitrary.is_empty() {
                return Err(ResolveError::Arbitrary { symbol: atom.symbol.clone() });
            }
            let entry = match &atom.definition {
                Definition::Special { function, .. } => {
                    Resolved {
                        quantity: Quantity { factor: BigRational::one(), ..quantity.clone() },
                        scale: Scale::Special {
                            function: Function::named(function).ok_or_else(|| {
                                ResolveError::Function {
                                    symbol: atom.symbol.clone(),
                                    function: function.clone(),
                                }
                            })?,
                            argument: quantity,
                        },
                    }
                }
                Definition::Ratio { .. } | Definition::Base { .. } => {
                    Resolved { quantity, scale: Scale::Ratio }
                }
            };
            if let Some(slot) = resolved.get_mut(index) {
                *slot = Some(entry);
                progressed = true;
            }
        }
        if waiting.is_empty() {
            return Ok(resolved.into_iter().flatten().collect());
        }
        if !progressed {
            return Err(ResolveError::Cycle(waiting));
        }
    }
}

fn blocked(
    symbol: &str,
    definition: &str,
    error: ParseError<usize, Token<'_>, Blocked>,
) -> ResolveError {
    let symbol = symbol.to_owned();
    match error {
        ParseError::User { error: Blocked::Unknown(unknown) } => {
            ResolveError::Unknown { symbol, unknown }
        }
        ParseError::User { error: Blocked::Special(special) } => {
            ResolveError::Special { symbol, special }
        }
        ParseError::User { error: Blocked::Exponent } => ResolveError::Exponent { symbol },
        other => {
            ResolveError::Syntax {
                symbol,
                definition: definition.to_owned(),
                message: other.to_string(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use num_bigint::BigInt;
    use num_rational::BigRational;

    use super::{Function, Quantity, ResolveError, Resolved, Scale, decimal, resolve};
    use crate::{
        essence::{read, sample},
        properties::simple_units,
    };

    fn ratio(numerator: i64, denominator: i64) -> BigRational {
        BigRational::new(BigInt::from(numerator), BigInt::from(denominator))
    }

    fn table(prefixes: &str, units: &str) -> Result<BTreeMap<String, Resolved>, ResolveError> {
        let essence = read(&sample(prefixes, units)).unwrap();
        let spellings = simple_units(&essence).unwrap();
        let resolved = resolve(&essence, &spellings)?;
        Ok(essence.atoms.iter().map(|atom| atom.symbol.clone()).zip(resolved).collect())
    }

    #[test]
    fn decimals_are_exact() {
        assert_eq!(decimal("254e-2").unwrap(), ratio(127, 50));
        assert_eq!(
            decimal("6.67430e-11").unwrap(),
            BigRational::new(BigInt::from(66743), BigInt::from(10).pow(15))
        );
        assert_eq!(decimal("1e3").unwrap(), ratio(1000, 1));
        assert_eq!(decimal("0.5").unwrap(), ratio(1, 2));
        for invalid in ["", ".5", "1e", "1.2.3", "a", "1e-x"] {
            assert_eq!(decimal(invalid), Err(ResolveError::Number(invalid.to_owned())));
        }
    }

    #[test]
    fn definitions_resolve_in_any_order() {
        let resolved = table(
            r#"<prefix Code="c"><value value="1e-2"/></prefix>"#,
            r#"<unit Code="[ft_i]" isMetric="no"><value Unit="[in_i]" value="12"/></unit>
<unit Code="[in_i]" isMetric="no"><value Unit="cm" value="254e-2"/></unit>"#,
        )
        .unwrap();
        let foot = &resolved["[ft_i]"].quantity;
        assert_eq!(foot.factor, ratio(381, 1250));
        assert_eq!(foot.base, [1, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_leading_solidus_inverts_the_first_component() {
        let resolved = table(
            "",
            r#"<unit Code="[pi]" isMetric="no"><value Unit="1" value="3"/></unit>
<unit Code="Oe" isMetric="yes"><value Unit="/[pi].C/s/m" value="250"/></unit>"#,
        )
        .unwrap();
        let oersted = &resolved["Oe"].quantity;
        assert_eq!(oersted.factor, ratio(250, 3));
        assert_eq!(oersted.base, [-1, -1, 0, 0, 0, 1, 0]);
    }

    #[test]
    fn a_special_unit_takes_the_dimension_of_its_argument() {
        let resolved = table(
            "",
            r#"<unit Code="[degF]" isMetric="no" isSpecial="yes"><value Unit="degf(5 K/9)"><function name="degF" value="5" Unit="K/9"/></value></unit>"#,
        )
        .unwrap();
        let fahrenheit = &resolved["[degF]"];
        assert_eq!(fahrenheit.quantity.factor, ratio(1, 1));
        assert_eq!(fahrenheit.quantity.base, [0, 0, 0, 0, 1, 0, 0]);
        let Scale::Special { function, argument } = &fahrenheit.scale else {
            panic!("{fahrenheit:?}")
        };
        assert_eq!(*function, Function::Fahrenheit);
        assert_eq!(argument.factor, ratio(5, 9));
    }

    #[test]
    fn arbitrary_units_get_a_dimension_each_unless_defined_by_another() {
        let resolved = table(
            "",
            r#"<unit Code="[iU]" isMetric="yes" isArbitrary="yes"><value Unit="1" value="1"/></unit>
<unit Code="[IU]" isMetric="yes" isArbitrary="yes"><value Unit="[iU]" value="1"/></unit>
<unit Code="[CFU]" isMetric="no" isArbitrary="yes"><value Unit="1" value="1"/></unit>"#,
        )
        .unwrap();
        assert_eq!(resolved["[iU]"].quantity.arbitrary, BTreeMap::from([(0, 1)]));
        assert_eq!(resolved["[IU]"].quantity, resolved["[iU]"].quantity);
        assert_eq!(resolved["[CFU]"].quantity.arbitrary, BTreeMap::from([(1, 1)]));
    }

    #[test]
    fn arbitrary_units_defined_through_no_arbitrary_unit_are_refused() {
        for (value, unit) in [("10", "1"), ("1", "g"), ("1", "mg")] {
            let atom = format!(
                r#"<unit Code="[U]" isMetric="no" isArbitrary="yes"><value Unit="{unit}" value="{value}"/></unit>"#
            );
            assert_eq!(
                table(r#"<prefix Code="m"><value value="1e-3"/></prefix>"#, &atom),
                Err(ResolveError::Arbitrary { symbol: "[U]".into() }),
                "{value} {unit}"
            );
        }
    }

    #[test]
    fn broken_definitions_are_reported() {
        let unit = |code: &str, definition: &str| {
            format!(
                r#"<unit Code="{code}" isMetric="no"><value Unit="{definition}" value="1"/></unit>"#
            )
        };
        assert_eq!(
            table("", &(unit("a", "b") + &unit("b", "a"))),
            Err(ResolveError::Cycle(vec!["a".into(), "b".into()]))
        );
        assert_eq!(
            table("", &unit("a", "zz")),
            Err(ResolveError::Unknown { symbol: "a".into(), unknown: "zz".into() })
        );
        assert!(matches!(table("", &unit("a", "m..s")), Err(ResolveError::Syntax { .. })));
        let special = r#"<unit Code="Cel" isMetric="yes" isSpecial="yes"><value Unit="cel(1 K)"><function name="Cel" value="1" Unit="K"/></value></unit>"#;
        assert_eq!(
            table("", &(special.to_owned() + &unit("a", "Cel"))),
            Err(ResolveError::Special { symbol: "a".into(), special: "Cel".into() })
        );
        let unknown = special.replace(r#"name="Cel""#, r#"name="cosh""#);
        assert_eq!(
            table("", &unknown),
            Err(ResolveError::Function { symbol: "Cel".into(), function: "cosh".into() })
        );
    }

    #[test]
    fn the_table_of_ucum_resolves() {
        let essence = read(include_str!("../../ucum/ucum-essence.xml")).unwrap();
        let spellings = simple_units(&essence).unwrap();
        let resolved = resolve(&essence, &spellings).unwrap();
        assert_eq!(resolved.len(), 312);
        let by_symbol: BTreeMap<&str, &Resolved> =
            essence.atoms.iter().map(|atom| atom.symbol.as_str()).zip(&resolved).collect();
        assert_eq!(by_symbol["[in_i]"].quantity.factor, ratio(127, 5000));
        assert_eq!(by_symbol["mol"].quantity.factor, decimal("6.02214076e23").unwrap());
        assert_eq!(
            by_symbol["L"].quantity,
            Quantity {
                factor: ratio(1, 1000),
                base: [3, 0, 0, 0, 0, 0, 0],
                arbitrary: BTreeMap::new()
            }
        );
        assert_eq!(
            by_symbol
                .values()
                .filter(|resolved| matches!(resolved.scale, Scale::Special { .. }))
                .count(),
            21
        );
    }
}
