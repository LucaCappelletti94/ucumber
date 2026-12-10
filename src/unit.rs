//! Units read from text through the grammar and the table.

use core::{fmt, str::FromStr};

use lalrpop_util::ParseError;

use crate::{
    conversion::{self, ConversionError, Map},
    exact::Rational,
    grammar::{Exponent, Semantics, Sign, Tokens, UnitParser},
    lookup::{self, Function, Scale},
    natural::Natural,
    ratio::Ratio,
    special::Shape,
    table::{ARBITRARY_DIMENSIONS, ATOMS, PREFIXES},
};

/// The longest text read as a unit, in bytes.
pub const MAXIMUM_LENGTH: usize = 256;

/// The symbols of the base units, in the order of their exponents.
const BASE_UNITS: [&str; 7] = ["m", "s", "g", "rad", "K", "C", "cd"];

/// The exponents of the seven base units and of the arbitrary units.
type Exponents = [i8; 7 + ARBITRARY_DIMENSIONS];

/// Why a text is no unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum UnitError {
    /// The text is longer than [`MAXIMUM_LENGTH`] bytes.
    #[error("the unit is {length} bytes long, more than the {MAXIMUM_LENGTH} read")]
    TooLong {
        /// The length of the text in bytes.
        length: usize,
    },
    /// The text breaks the grammar at a byte offset.
    #[error("the unit breaks the grammar at byte {offset}")]
    Syntax {
        /// The byte offset of the first character the grammar refuses.
        offset: usize,
    },
    /// A symbol names no unit, or a prefix stands before a unit that takes
    /// none.
    #[error("bytes {start} to {end} name no unit")]
    UnknownSymbol {
        /// The byte offset of the symbol.
        start: usize,
        /// The byte offset after the symbol.
        end: usize,
    },
    /// An exponent, written or accumulated, lies outside -127 to 127.
    #[error("an exponent lies outside -127 to 127")]
    Exponent,
    /// The numerator or the denominator of the factor reaches 2^4096.
    #[error("the factor of the unit needs more than 4096 bits")]
    Factor,
    /// A special unit, such as `Cel` or `[pH]`, stands in a product, a
    /// quotient or with an exponent, where only the whole unit may be one.
    #[error("a special unit takes no exponent and stands in no product or quotient")]
    Special,
}

/// A unit of measure.
///
/// `Display` writes a canonical form that reads back as an equal unit. A
/// special unit is written as its prefix and symbol. Any other unit is written
/// as the numerator of its factor, its base and arbitrary units in the byte
/// order of their symbols with their exponents, and the denominator of its
/// factor after a `/`, so `N` is written `1000.g.m.s-2` and `mL` is written
/// `m3/1000000`. The text of a factor near 2^4096 runs past
/// [`MAXIMUM_LENGTH`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unit {
    factor: Ratio,
    exponents: Exponents,
    special: Option<Special>,
}

/// The function of a special unit and the quantity its values count.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Special {
    function: Function,
    argument: Ratio,
}

impl Unit {
    /// Whether two units measure the same kind of quantity, so that a value
    /// converts between them.
    #[must_use]
    pub fn is_commensurable(&self, other: &Self) -> bool {
        self.exponents == other.exponents
    }

    /// Whether the unit is on a ratio scale, where zero means none of the
    /// quantity and values add. Special units such as `Cel` and `[pH]` are
    /// not.
    #[must_use]
    pub fn is_ratio_scale(&self) -> bool {
        self.special.is_none()
    }

    /// Converts a value of this unit into the target unit. Units on a ratio
    /// scale, `Cel`, `[degF]` and `[degRe]` convert exactly and round once to
    /// the nearest `f64`. The functions of the other special units are
    /// computed with `libm`.
    ///
    /// # Errors
    ///
    /// [`ConversionError::Incommensurable`] when the units measure different
    /// kinds of quantity, [`ConversionError::NotFinite`] for an infinite or
    /// NaN value, [`ConversionError::Domain`] for a value outside the domain
    /// of a special unit's function, and [`ConversionError::Range`] when the
    /// result lies beyond the range of `f64`.
    pub fn convert(&self, value: f64, target: &Self) -> Result<f64, ConversionError> {
        if !self.is_commensurable(target) {
            return Err(ConversionError::Incommensurable);
        }
        if !value.is_finite() {
            return Err(ConversionError::NotFinite);
        }
        conversion::convert(value, &self.map(), &target.map())
    }

    /// How the unit maps its values to quantities in the base units.
    fn map(&self) -> Map {
        let scale = Rational::from_ratio(&self.factor);
        let Some(Special { function, argument }) = &self.special else {
            return Map::Affine { scale, offset: Rational::zero() };
        };
        let argument = Rational::from_ratio(argument);
        match function.shape() {
            Shape::Affine { hundredths } => {
                let offset = Rational::from_fraction(hundredths, 100);
                Map::Affine { scale: argument.mul(&scale), offset: argument.mul(&offset) }
            }
            Shape::Curve(curve) => Map::Curve { curve, prefix: scale, argument },
        }
    }

    /// Whether a text is a unit in the strict spelling, which writes no `+`
    /// before an exponent, no leading zero in one, neither the exponent 0 nor
    /// 1, and no parentheses around a single component. `m2`, `m-1` and
    /// `kg/(m.s2)` are strict, while `m+2`, `m02`, `m1`, `m0` and `(m)` are
    /// not.
    ///
    /// # Errors
    ///
    /// The [`UnitError`] of a text that is no unit.
    pub fn is_strict(text: &str) -> Result<bool, UnitError> {
        Ok(read(text)?.strict)
    }
}

impl FromStr for Unit {
    type Err = UnitError;

    fn from_str(text: &str) -> Result<Self, UnitError> {
        let term = read(text)?;
        Ok(Self { factor: term.factor, exponents: term.exponents, special: term.special })
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(special) = &self.special {
            let prefix = if self.factor == Ratio::one() {
                ""
            } else {
                PREFIXES
                    .iter()
                    .find(|prefix| {
                        Ratio::from_factor(&prefix.factor).as_ref() == Some(&self.factor)
                    })
                    .ok_or(fmt::Error)?
                    .symbol
            };
            return write!(formatter, "{prefix}{}", special.symbol().ok_or(fmt::Error)?);
        }
        let (numerator, denominator) = self.factor.terms();
        let mut separator = "";
        if !numerator.is_one() {
            write!(formatter, "{numerator}")?;
            separator = ".";
        }
        let mut components = [("", 0_i8); 7 + ARBITRARY_DIMENSIONS];
        let mut length = 0_usize;
        let present = self.exponents.iter().enumerate().filter(|(_, exponent)| **exponent != 0);
        for (component, (index, exponent)) in components.iter_mut().zip(present) {
            *component = (symbol(index).ok_or(fmt::Error)?, *exponent);
            length = length.saturating_add(1);
        }
        let components = components.get_mut(..length).unwrap_or_default();
        components.sort_unstable_by_key(|(symbol, _)| *symbol);
        for (symbol, exponent) in components.iter() {
            write!(formatter, "{separator}{symbol}")?;
            if *exponent != 1 {
                write!(formatter, "{exponent}")?;
            }
            separator = ".";
        }
        if separator.is_empty() {
            formatter.write_str("1")?;
        }
        if !denominator.is_one() {
            write!(formatter, "/{denominator}")?;
        }
        Ok(())
    }
}

impl Special {
    /// The symbol of the first atom of the table with this function and
    /// argument.
    fn symbol(&self) -> Option<&'static str> {
        let matches = |scale: &Scale| {
            matches!(scale, Scale::Special { function, argument }
                if *function == self.function
                    && Ratio::from_factor(argument).as_ref() == Some(&self.argument))
        };
        ATOMS.iter().find(|atom| matches(&atom.scale)).map(|atom| atom.symbol)
    }
}

/// The symbol of a base unit, or of the first atom of the table with an
/// arbitrary dimension, by the index of its exponent.
fn symbol(index: usize) -> Option<&'static str> {
    BASE_UNITS.get(index).copied().or_else(|| {
        let arbitrary = index.checked_sub(BASE_UNITS.len())?;
        ATOMS
            .iter()
            .find(|atom| atom.dimension.arbitrary.map(usize::from) == Some(arbitrary))
            .map(|atom| atom.symbol)
    })
}

/// Reads a text with the grammar and the table.
fn read(text: &str) -> Result<Term, UnitError> {
    if text.len() > MAXIMUM_LENGTH {
        return Err(UnitError::TooLong { length: text.len() });
    }
    let reader = Reader { text };
    UnitParser::new().parse(&reader, Tokens::new(text)).map_err(|error| {
        match error {
            ParseError::InvalidToken { location }
            | ParseError::UnrecognizedEof { location, .. } => {
                UnitError::Syntax { offset: location }
            }
            ParseError::UnrecognizedToken { token: (offset, _, _), .. }
            | ParseError::ExtraToken { token: (offset, _, _) } => UnitError::Syntax { offset },
            ParseError::User { error } => error,
        }
    })
}

/// What a term of the grammar reduces to.
#[derive(Debug, Clone)]
struct Term {
    factor: Ratio,
    exponents: Exponents,
    special: Option<Special>,
    /// Whether the term is written in the strict spelling.
    strict: bool,
    /// Whether the term is a product or a quotient.
    product: bool,
}

impl Term {
    fn number(factor: Ratio) -> Self {
        Self {
            factor,
            exponents: [0; 7 + ARBITRARY_DIMENSIONS],
            special: None,
            strict: true,
            product: false,
        }
    }

    fn power(self, exponent: i8) -> Result<Self, UnitError> {
        let mut exponents = self.exponents;
        for power in &mut exponents {
            *power = bounded(power.checked_mul(exponent))?;
        }
        Ok(Self {
            factor: self.factor.checked_pow(exponent).ok_or(UnitError::Factor)?,
            exponents,
            special: None,
            ..self
        })
    }

    fn times(self, other: &Self) -> Result<Self, UnitError> {
        if self.special.is_some() || other.special.is_some() {
            return Err(UnitError::Special);
        }
        let mut exponents = self.exponents;
        for (power, other) in exponents.iter_mut().zip(other.exponents) {
            *power = bounded(power.checked_add(other))?;
        }
        Ok(Self {
            factor: self.factor.checked_mul(&other.factor).ok_or(UnitError::Factor)?,
            exponents,
            special: None,
            strict: self.strict && other.strict,
            product: true,
        })
    }

    fn inverse(self) -> Result<Self, UnitError> {
        if self.special.is_some() {
            return Err(UnitError::Special);
        }
        self.power(-1)
    }
}

/// An exponent in -127 to 127.
fn bounded(exponent: Option<i8>) -> Result<i8, UnitError> {
    exponent.filter(|exponent| *exponent != i8::MIN).ok_or(UnitError::Exponent)
}

/// Gives meaning to what the parser reads from one text.
struct Reader<'text> {
    text: &'text str,
}

impl Reader<'_> {
    /// The byte offsets of a symbol the parser took from the text.
    fn span(&self, symbol: &str) -> (usize, usize) {
        let start = symbol.as_ptr().addr().saturating_sub(self.text.as_ptr().addr());
        (start, start.saturating_add(symbol.len()))
    }
}

impl Semantics for Reader<'_> {
    type Value = Term;
    type Error = UnitError;

    fn simple(&self, symbol: &str, exponent: Option<Exponent<'_>>) -> Result<Term, UnitError> {
        let unknown = || {
            let (start, end) = self.span(symbol);
            UnitError::UnknownSymbol { start, end }
        };
        let (prefix, atom) = lookup::simple(symbol).ok_or_else(unknown)?;
        let mut factor = Ratio::from_factor(&atom.factor).ok_or(UnitError::Factor)?;
        if let Some(prefix) = prefix {
            let prefix = Ratio::from_factor(&prefix.factor).ok_or(UnitError::Factor)?;
            factor = factor.checked_mul(&prefix).ok_or(UnitError::Factor)?;
        }
        let mut exponents = [0; 7 + ARBITRARY_DIMENSIONS];
        for (power, base) in exponents.iter_mut().zip(atom.dimension.base) {
            *power = base;
        }
        if let Some(arbitrary) = atom.dimension.arbitrary {
            let index = usize::from(arbitrary).checked_add(7).ok_or_else(unknown)?;
            *exponents.get_mut(index).ok_or_else(unknown)? = 1;
        }
        let special = match &atom.scale {
            Scale::Ratio => None,
            // The tangent is taken of the angle in radians.
            Scale::Special { function: Function::TangentTimes100, .. } => {
                Some(Special { function: Function::TangentTimes100, argument: Ratio::one() })
            }
            Scale::Special { function, argument } => {
                Some(Special {
                    function: *function,
                    argument: Ratio::from_factor(argument).ok_or(UnitError::Factor)?,
                })
            }
        };
        let term = Term { factor, exponents, special, strict: true, product: false };
        let Some(Exponent { sign, digits }) = exponent else { return Ok(term) };
        if term.special.is_some() {
            return Err(UnitError::Special);
        }
        let magnitude = digits.parse::<i8>().map_err(|_| UnitError::Exponent)?;
        let exponent = if sign == Sign::Minus { magnitude.checked_neg() } else { Some(magnitude) };
        let mut term = term.power(exponent.ok_or(UnitError::Exponent)?)?;
        // A leading zero writes either the exponent 0 or a padded one.
        term.strict = sign != Sign::Plus
            && !digits.starts_with('0')
            && (magnitude != 1 || sign == Sign::Minus);
        Ok(term)
    }

    fn factor(&self, digits: &str) -> Result<Term, UnitError> {
        let integer = Natural::from_decimal(digits).ok_or(UnitError::Factor)?;
        Ok(Term::number(Ratio::from_integer(integer).ok_or(UnitError::Factor)?))
    }

    fn unity(&self) -> Term {
        Term::number(Ratio::one())
    }

    fn parenthesized(&self, term: Term) -> Result<Term, UnitError> {
        Ok(Term { strict: term.strict && term.product, product: false, ..term })
    }

    fn invert(&self, value: Term) -> Result<Term, UnitError> {
        value.inverse()
    }

    fn multiply(&self, left: Term, right: Term) -> Result<Term, UnitError> {
        left.times(&right)
    }

    fn divide(&self, left: Term, right: Term) -> Result<Term, UnitError> {
        left.times(&right.inverse()?)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{MAXIMUM_LENGTH, Unit, UnitError};
    use crate::table::{ATOMS, PREFIXES};

    fn unit(text: &str) -> Unit {
        text.parse().unwrap_or_else(|error| panic!("{text}: {error}"))
    }

    fn error(text: &str) -> UnitError {
        text.parse::<Unit>().expect_err(text)
    }

    #[test]
    fn equivalent_spellings_are_equal_units() {
        assert_eq!(unit("km"), unit("1000.m"));
        assert_eq!(unit("N"), unit("kg.m/s2"));
        assert_eq!(unit("m/s/s"), unit("m.s-2"));
        assert_eq!(unit("((m))"), unit("m"));
        assert_eq!(unit("m{length}"), unit("m"));
        assert_eq!(unit("{cells}"), unit("1"));
        assert_eq!(unit("10*3"), unit("1000"));
        assert_eq!(unit("[in_i]"), unit("254.10*-4.m"));
        assert_eq!(unit("%[slope]"), unit("[p'diop]"));
        assert_ne!(unit("km"), unit("m"));
    }

    #[test]
    fn equal_units_hash_alike() {
        let units: HashSet<Unit> =
            ["km", "1000.m", "N", "kg.m/s2", "%[slope]", "[p'diop]"].map(unit).into();
        assert_eq!(units.len(), 3);
    }

    #[test]
    fn a_unit_writes_its_canonical_form() {
        for (text, written) in [
            ("km", "1000.m"),
            ("N", "1000.g.m.s-2"),
            ("mL", "m3/1000000"),
            ("%", "1/100"),
            ("{cells}", "1"),
            ("/s", "s-1"),
            ("[IU]/L", "1000.[IU].m-3"),
            ("[iU]", "[IU]"),
            ("mCel", "mCel"),
            ("dB[W]", "dB[W]"),
            ("%[slope]", "[p'diop]"),
        ] {
            assert_eq!(unit(text).to_string(), written, "{text}");
        }
    }

    #[test]
    fn every_simple_unit_writes_a_strict_text_that_reads_back_as_itself() {
        for atom in &ATOMS {
            let prefixes = PREFIXES.iter().filter(|_| atom.metric).map(|prefix| prefix.symbol);
            for prefix in core::iter::once("").chain(prefixes) {
                let parsed = unit(&format!("{prefix}{}", atom.symbol));
                let written = parsed.to_string();
                assert_eq!(
                    Unit::is_strict(&written),
                    Ok(true),
                    "{prefix}{} {written}",
                    atom.symbol
                );
                assert_eq!(unit(&written), parsed, "{prefix}{} {written}", atom.symbol);
            }
        }
    }

    #[test]
    fn a_leading_solidus_inverts_the_first_component() {
        assert_eq!(unit("/s.m"), unit("m/s"));
        assert_eq!(unit("Oe"), unit("250/[pi].A/m"));
    }

    #[test]
    fn commensurable_units_share_their_exponents() {
        assert!(unit("mmol/L").is_commensurable(&unit("/L")));
        assert!(unit("Cel").is_commensurable(&unit("K")));
        assert!(unit("[pH]").is_commensurable(&unit("mol/L")));
        assert!(unit("[IU]/L").is_commensurable(&unit("[iU]/mL")));
        assert!(!unit("[IU]").is_commensurable(&unit("[CFU]")));
        assert!(!unit("m").is_commensurable(&unit("s")));
    }

    #[test]
    fn special_units_stand_alone() {
        assert!(!unit("Cel").is_ratio_scale());
        assert!(!unit("mCel{x}").is_ratio_scale());
        assert!(!unit("(dB[10.nV])").is_ratio_scale());
        assert!(unit("K").is_ratio_scale());
        for text in ["Cel/s", "4.Cel", "Cel2", "Cel1", "/[pH]", "m.Cel", "(Cel).m"] {
            assert_eq!(error(text), UnitError::Special, "{text}");
        }
    }

    #[test]
    fn unknown_symbols_are_located() {
        assert_eq!(error("m.foo/s"), UnitError::UnknownSymbol { start: 2, end: 5 });
        assert_eq!(error("k[in_i]"), UnitError::UnknownSymbol { start: 0, end: 7 });
    }

    #[test]
    fn syntax_errors_are_located() {
        assert_eq!(error("m..s"), UnitError::Syntax { offset: 2 });
        assert_eq!(error("m s"), UnitError::Syntax { offset: 1 });
        assert_eq!(error(""), UnitError::Syntax { offset: 0 });
        assert_eq!(error("(m"), UnitError::Syntax { offset: 2 });
        assert_eq!(error("0"), UnitError::Syntax { offset: 0 });
    }

    #[test]
    fn bounds_of_length_exponents_and_factors_hold() {
        let longest = format!("m{{{}}}", "a".repeat(MAXIMUM_LENGTH - 3));
        assert_eq!(longest.len(), MAXIMUM_LENGTH);
        assert!(longest.parse::<Unit>().is_ok());
        let long = format!("m{{{}}}", "a".repeat(MAXIMUM_LENGTH - 2));
        assert_eq!(error(&long), UnitError::TooLong { length: MAXIMUM_LENGTH + 1 });
        assert_eq!(error("[pi]20"), UnitError::Factor);
        assert_eq!(error("[pi]10.[pi]10"), UnitError::Factor);
        assert!("m127".parse::<Unit>().is_ok());
        assert!("m-127".parse::<Unit>().is_ok());
        assert_eq!(error("m128"), UnitError::Exponent);
        assert_eq!(error("m-128"), UnitError::Exponent);
        assert_eq!(error("m99999999999999999999"), UnitError::Exponent);
        assert_eq!(error("m100.m27.m"), UnitError::Exponent);
        assert_eq!(error("m-100.m-27.m-1"), UnitError::Exponent);
        assert_eq!(error("(m100.m27)2"), UnitError::Syntax { offset: 10 });
        assert!("[pi]19".parse::<Unit>().is_ok());
    }

    #[test]
    fn the_strict_spelling_refuses_signs_zeros_unit_exponents_and_lone_parentheses() {
        for text in [
            "m2",
            "m-1",
            "m-2",
            "m10",
            "/s",
            "kg/(m.s2)",
            "(m.s)",
            "m.s",
            "10*3",
            "10*-3",
            "{cells}",
            "mCel",
            "m{a}",
            "(m.s){a}",
            "4.m",
        ] {
            assert_eq!(Unit::is_strict(text), Ok(true), "{text}");
        }
        for text in [
            "m+2", "m02", "m-02", "m1", "m+1", "m01", "m0", "m-0", "m00", "(m)", "((m))",
            "((m.s))", "kg/(m)", "(10)", "({a})", "(m){a}", "m.s+2", "(m2).s",
        ] {
            assert_eq!(Unit::is_strict(text), Ok(false), "{text}");
        }
        assert_eq!(Unit::is_strict("m.foo"), Err(UnitError::UnknownSymbol { start: 2, end: 5 }));
        assert_eq!(unit("m+2"), unit("m2"));
    }
}
