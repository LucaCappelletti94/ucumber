//! Units read from text through the grammar and the table.

use alloc::boxed::Box;
use core::str::FromStr;

use lalrpop_util::ParseError;
use once_cell::race::OnceBox;

use crate::{
    conversion::{self, ConversionError, Map},
    exact::Rational,
    grammar::{Exponent, Semantics, Sign, UnitParser},
    lookup::{self, Function, Scale},
    natural::Natural,
    ratio::Ratio,
    special::{Curve, Shape},
    table::ARBITRARY_DIMENSIONS,
};

/// The parser, whose lexer takes longer to build than a unit takes to read.
static PARSER: OnceBox<UnitParser> = OnceBox::new();

/// The longest text read as a unit, in bytes (M3).
pub const MAXIMUM_LENGTH: usize = 256;

/// The exponents of the seven base units and of the arbitrary units.
type Exponents = [i8; 7 + ARBITRARY_DIMENSIONS];

/// Why a text is no unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    factor: Ratio,
    exponents: Exponents,
    special: Option<Special>,
}

/// The function of a special unit and the quantity its values count.
#[derive(Debug, Clone, PartialEq, Eq)]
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
            // The tangent is taken of the angle in radians (M4).
            Shape::Curve(Curve::Tangent) => {
                Map::Curve { curve: Curve::Tangent, prefix: scale, argument: Rational::one() }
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

/// Reads a text with the grammar and the table.
fn read(text: &str) -> Result<Term, UnitError> {
    if text.len() > MAXIMUM_LENGTH {
        return Err(UnitError::TooLong { length: text.len() });
    }
    let reader = Reader { text };
    let parser = PARSER.get_or_init(|| Box::new(UnitParser::new()));
    parser.parse(&reader, text).map_err(|error| {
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
    use super::{MAXIMUM_LENGTH, Unit, UnitError};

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
        assert_ne!(unit("km"), unit("m"));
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
        let long = "m".repeat(MAXIMUM_LENGTH + 1);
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
