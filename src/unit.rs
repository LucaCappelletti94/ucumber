//! Units read from text through the grammar and the table.

use core::{fmt, str::FromStr};

use lalrpop_util::ParseError;

use crate::{
    conversion::{self, ConversionError, Map},
    exact::{self, Rational},
    grammar::{Exponent, Semantics, Sign, Tokens, UnitParser},
    lookup::{self, Function},
    natural::Natural,
    ratio::Ratio,
    special::{Curve, Shape},
    table::{ARBITRARY_DIMENSIONS, ATOMS, PREFIXES},
};

/// The longest text read as a unit, in bytes.
pub const MAXIMUM_LENGTH: usize = 256;

/// The symbols of the base units, in the order of their exponents.
const BASE_UNITS: [&str; 7] = ["m", "s", "g", "rad", "K", "C", "cd"];

/// The index of the exponent of the gram.
const GRAM: usize = 2;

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

/// Why [`Unit::validate_strict`] or [`Unit::validate_commensurable`] refuses
/// its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ValidationError {
    /// A text is no unit.
    #[error(transparent)]
    Unit(#[from] UnitError),
    /// The text is a unit in a spelling that is not strict.
    #[error("the unit is not in its strict spelling")]
    NotStrict,
    /// The units measure different kinds of quantity.
    #[error("the units measure different kinds of quantity")]
    Incommensurable,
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

/// The kind of quantity a unit measures, as the exponents of its base and
/// arbitrary units.
///
/// `Display` writes its coherent unit, the base and arbitrary units with
/// `kg` for the gram in the byte order of their symbols and their exponents,
/// so the dimension of `N` is written `kg.m.s-2` and that of `%` is written
/// `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dimension {
    exponents: Exponents,
}

/// The shape of the scale of a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scale {
    /// Zero means none of the quantity and values add, as in `m` and `K`.
    Ratio,
    /// A ratio scale shifted by an offset, as in `Cel`, `[degF]` and
    /// `[degRe]`.
    Affine,
    /// A logarithm of the quantity, as in `[pH]`, `B` and `Np`.
    Logarithm,
    /// The square root of the quantity, as in `[m/s2/Hz^(1/2)]`.
    SquareRoot,
    /// A hundred times the tangent of an angle, as in `%[slope]`.
    Tangent,
}

impl Unit {
    /// The unit `1`.
    #[must_use]
    pub const fn one() -> Self {
        Self { factor: Ratio::one(), exponents: [0; 7 + ARBITRARY_DIMENSIONS], special: None }
    }

    /// The product of two units, as the text joining them with `.` reads.
    ///
    /// # Errors
    ///
    /// [`UnitError::Exponent`] when an exponent leaves -127 to 127,
    /// [`UnitError::Factor`] when the factor reaches 2^4096, and
    /// [`UnitError::Special`] when either unit is on no ratio scale.
    pub fn product(&self, other: &Self) -> Result<Self, UnitError> {
        self.combine(other, false)
    }

    /// The quotient of two units, as the text joining them with `/` reads.
    ///
    /// # Errors
    ///
    /// As [`Unit::product`].
    pub fn quotient(&self, other: &Self) -> Result<Self, UnitError> {
        self.combine(other, true)
    }

    /// The product with `other`, or with its reciprocal, which has the
    /// negated exponents and the reciprocal factor.
    fn combine(&self, other: &Self, reciprocal: bool) -> Result<Self, UnitError> {
        if self.special.is_some() || other.special.is_some() {
            return Err(UnitError::Special);
        }
        let mut exponents = self.exponents;
        for (power, other) in exponents.iter_mut().zip(other.exponents) {
            let combined =
                if reciprocal { power.checked_sub(other) } else { power.checked_add(other) };
            *power = bounded(combined)?;
        }
        let factor = if reciprocal {
            self.factor.checked_div(&other.factor)
        } else {
            self.factor.checked_mul(&other.factor)
        };
        Ok(Self { factor: factor.ok_or(UnitError::Factor)?, exponents, special: None })
    }

    /// The unit raised to an exponent.
    ///
    /// # Errors
    ///
    /// As [`Unit::product`], [`UnitError::Exponent`] also for the exponent
    /// -128.
    pub fn power(&self, exponent: i8) -> Result<Self, UnitError> {
        if self.special.is_some() {
            return Err(UnitError::Special);
        }
        let exponent = bounded(Some(exponent))?;
        let mut exponents = self.exponents;
        for power in &mut exponents {
            *power = bounded(power.checked_mul(exponent))?;
        }
        Ok(Self {
            factor: self.factor.checked_pow(exponent).ok_or(UnitError::Factor)?,
            exponents,
            special: None,
        })
    }

    /// The kind of quantity the unit measures.
    #[must_use]
    pub const fn dimension(&self) -> Dimension {
        Dimension { exponents: self.exponents }
    }

    /// The shape of the scale of the unit.
    #[must_use]
    pub fn scale(&self) -> Scale {
        let Some(special) = &self.special else { return Scale::Ratio };
        match special.function.shape() {
            Shape::Affine { .. } => Scale::Affine,
            Shape::Curve(Curve::Logarithm { .. }) => Scale::Logarithm,
            Shape::Curve(Curve::SquareRoot) => Scale::SquareRoot,
            Shape::Curve(Curve::Tangent) => Scale::Tangent,
        }
    }

    /// The coherent unit of the unit's dimension, the UCUM base units with
    /// `kg` for the gram, for a unit on a ratio or an affine scale, so `mmol/L`
    /// gives `m-3`, `N` gives `kg.m.s-2` and `Cel` gives `K`. A unit on
    /// another scale gives itself.
    #[must_use]
    pub fn coherent(&self) -> Self {
        match self.scale() {
            Scale::Ratio | Scale::Affine => {
                Self {
                    factor: kilograms(self.exponents[GRAM]),
                    exponents: self.exponents,
                    special: None,
                }
            }
            Scale::Logarithm | Scale::SquareRoot | Scale::Tangent => self.clone(),
        }
    }

    /// The unit of the difference of two values of the unit. A unit on a
    /// ratio scale gives itself, and a unit on an affine scale gives the ratio
    /// unit of its step, so `Cel` gives `K`, `mCel` gives `mK` and `[degF]`
    /// gives `5.K/9`. A unit on a logarithm, square root or tangent scale gives
    /// `None`, as the difference of two of its values measures no quantity of
    /// one unit.
    #[must_use]
    pub fn step(&self) -> Option<Self> {
        let Some(special) = &self.special else { return Some(self.clone()) };
        match special.function.shape() {
            Shape::Affine { .. } => {
                Some(Self {
                    factor: prefixed(&self.factor, &special.argument),
                    exponents: self.exponents,
                    special: None,
                })
            }
            Shape::Curve(_) => None,
        }
    }

    /// The unit whose square is the unit, so `km2` gives `km` and `m2/9` gives
    /// `m/3`. A special unit, an odd exponent and a factor that is no square of
    /// a ratio give `None`.
    #[must_use]
    pub fn square_root(&self) -> Option<Self> {
        if self.special.is_some() {
            return None;
        }
        let mut exponents = self.exponents;
        for power in &mut exponents {
            if *power % 2 != 0 {
                return None;
            }
            *power /= 2;
        }
        Some(Self { factor: self.factor.square_root()?, exponents, special: None })
    }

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
        if self.special.is_none()
            && target.special.is_none()
            && let Some((numerator, denominator)) = self.factor.small_quotient(&target.factor)
        {
            return exact::scale(value, numerator, denominator).ok_or(ConversionError::Range);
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

    /// Accepts a text that is a unit in the strict spelling, which writes no
    /// `+` before an exponent, no leading zero in one, neither the exponent 0
    /// nor 1, and no parentheses around a single component. `m2`, `m-1` and
    /// `kg/(m.s2)` are strict, while `m+2`, `m02`, `m1`, `m0` and `(m)` are
    /// not.
    ///
    /// # Errors
    ///
    /// [`ValidationError::NotStrict`] for a unit in another spelling, and
    /// [`ValidationError::Unit`] for a text that is no unit.
    pub fn validate_strict(text: &str) -> Result<(), ValidationError> {
        if read(text)?.strict { Ok(()) } else { Err(ValidationError::NotStrict) }
    }

    /// Accepts two texts that are [commensurable](Unit::is_commensurable)
    /// units, in any spelling.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Incommensurable`] for units that measure different
    /// kinds of quantity, and [`ValidationError::Unit`] with the error of the
    /// first text that is no unit.
    pub fn validate_commensurable(left: &str, right: &str) -> Result<(), ValidationError> {
        if left.parse::<Self>()?.is_commensurable(&right.parse()?) {
            Ok(())
        } else {
            Err(ValidationError::Incommensurable)
        }
    }
}

impl FromStr for Unit {
    type Err = UnitError;

    fn from_str(text: &str) -> Result<Self, UnitError> {
        Ok(read(text)?.unit)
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
        write_units(formatter, &self.exponents, "g", separator)?;
        if !denominator.is_one() {
            write!(formatter, "/{denominator}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Dimension {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_units(formatter, &self.exponents, "kg", "")
    }
}

/// Writes the base and arbitrary units with their exponents in the byte order
/// of their symbols, the gram as `gram`, the first after `separator` and the
/// others after `.`, and `1` when neither the separator nor a unit is written.
fn write_units(
    formatter: &mut fmt::Formatter<'_>,
    exponents: &Exponents,
    gram: &'static str,
    mut separator: &str,
) -> fmt::Result {
    let mut components = [("", 0_i8); 7 + ARBITRARY_DIMENSIONS];
    let mut length = 0_usize;
    let present = exponents.iter().enumerate().filter(|(_, exponent)| **exponent != 0);
    for (component, (index, exponent)) in components.iter_mut().zip(present) {
        let symbol = if index == GRAM { gram } else { symbol(index).ok_or(fmt::Error)? };
        *component = (symbol, *exponent);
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
    Ok(())
}

/// The factor of `kg` raised to an exponent, in grams.
#[expect(clippy::expect_used, reason = "1000^127 lies below 2^1266, inside the bound of a factor")]
fn kilograms(exponent: i8) -> Ratio {
    Ratio::from_integer(Natural::from_u64(1000))
        .and_then(|thousand| thousand.checked_pow(exponent))
        .expect("the factor of kg to an exponent lies below 2^4096")
}

/// The factor of a prefix times the argument of a special unit.
#[expect(
    clippy::expect_used,
    reason = "a prefix and an argument of the table lie far below 2^4096"
)]
fn prefixed(prefix: &Ratio, argument: &Ratio) -> Ratio {
    prefix.checked_mul(argument).expect("a prefix times an argument lies below 2^4096")
}

impl Special {
    /// The symbol of the first atom of the table with this function and
    /// argument.
    fn symbol(&self) -> Option<&'static str> {
        let matches = |scale: &lookup::Scale| {
            matches!(scale, lookup::Scale::Special { function, argument }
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
    unit: Unit,
    /// Whether the term is written in the strict spelling.
    strict: bool,
    /// Whether the term is a product or a quotient.
    product: bool,
}

impl Term {
    fn number(factor: Ratio) -> Self {
        Self {
            unit: Unit { factor, exponents: [0; 7 + ARBITRARY_DIMENSIONS], special: None },
            strict: true,
            product: false,
        }
    }

    fn times(self, other: &Self) -> Result<Self, UnitError> {
        Ok(Self {
            unit: self.unit.product(&other.unit)?,
            strict: self.strict && other.strict,
            product: true,
        })
    }

    fn over(self, other: &Self) -> Result<Self, UnitError> {
        Ok(Self {
            unit: self.unit.quotient(&other.unit)?,
            strict: self.strict && other.strict,
            product: true,
        })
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
            lookup::Scale::Ratio => None,
            // The tangent is taken of the angle in radians.
            lookup::Scale::Special { function: Function::TangentTimes100, .. } => {
                Some(Special { function: Function::TangentTimes100, argument: Ratio::one() })
            }
            lookup::Scale::Special { function, argument } => {
                Some(Special {
                    function: *function,
                    argument: Ratio::from_factor(argument).ok_or(UnitError::Factor)?,
                })
            }
        };
        let unit = Unit { factor, exponents, special };
        let Some(Exponent { sign, digits }) = exponent else {
            return Ok(Term { unit, strict: true, product: false });
        };
        if unit.special.is_some() {
            return Err(UnitError::Special);
        }
        let magnitude = digits.parse::<i8>().map_err(|_| UnitError::Exponent)?;
        let exponent = if sign == Sign::Minus { magnitude.checked_neg() } else { Some(magnitude) };
        let unit = unit.power(exponent.ok_or(UnitError::Exponent)?)?;
        // A leading zero writes either the exponent 0 or a padded one.
        let strict = sign != Sign::Plus
            && !digits.starts_with('0')
            && (magnitude != 1 || sign == Sign::Minus);
        Ok(Term { unit, strict, product: false })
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
        Ok(Term { unit: value.unit.power(-1)?, ..value })
    }

    fn multiply(&self, left: Term, right: Term) -> Result<Term, UnitError> {
        left.times(&right)
    }

    fn divide(&self, left: Term, right: Term) -> Result<Term, UnitError> {
        left.over(&right)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{MAXIMUM_LENGTH, Scale, Unit, UnitError, ValidationError};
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
                    Unit::validate_strict(&written),
                    Ok(()),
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
    fn the_commensurability_validator_refuses_other_kinds_and_the_first_text_that_is_no_unit() {
        assert_eq!(Unit::validate_commensurable("mmol/L", "/L"), Ok(()));
        assert_eq!(Unit::validate_commensurable("Cel", "K"), Ok(()));
        assert_eq!(Unit::validate_commensurable("m+2", "(m2)"), Ok(()));
        assert_eq!(Unit::validate_commensurable("m", "s"), Err(ValidationError::Incommensurable));
        assert_eq!(
            Unit::validate_commensurable("m", "m.foo"),
            Err(ValidationError::Unit(error("m.foo")))
        );
        assert_eq!(
            Unit::validate_commensurable("furlong", "m.foo"),
            Err(ValidationError::Unit(error("furlong")))
        );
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
        assert_eq!(unit("[pi]").power(20), Err(UnitError::Factor));
        assert_eq!(error("[pi]10.[pi]10"), UnitError::Factor);
        assert_eq!(unit("[pi]10").product(&unit("[pi]10")), Err(UnitError::Factor));
        assert_eq!(unit("[pi]10").quotient(&unit("/[pi]10")), Err(UnitError::Factor));
        assert!("m127".parse::<Unit>().is_ok());
        assert_eq!(unit("m").power(127), Ok(unit("m127")));
        assert!("m-127".parse::<Unit>().is_ok());
        assert_eq!(unit("m").power(-127), Ok(unit("m-127")));
        assert_eq!(error("m128"), UnitError::Exponent);
        assert_eq!(unit("m64").power(2), Err(UnitError::Exponent));
        assert_eq!(error("m-128"), UnitError::Exponent);
        assert_eq!(unit("m").power(-128), Err(UnitError::Exponent));
        assert_eq!(error("m99999999999999999999"), UnitError::Exponent);
        assert_eq!(error("m100.m27.m"), UnitError::Exponent);
        assert_eq!(unit("m100.m27").product(&unit("m")), Err(UnitError::Exponent));
        assert_eq!(error("m-100.m-27.m-1"), UnitError::Exponent);
        assert_eq!(unit("m-100.m-27").quotient(&unit("m")), Err(UnitError::Exponent));
        assert_eq!(error("(m100.m27)2"), UnitError::Syntax { offset: 10 });
        assert!("[pi]19".parse::<Unit>().is_ok());
        assert_eq!(unit("[pi]").power(19), Ok(unit("[pi]19")));
    }

    #[test]
    fn products_quotients_and_powers_equal_the_units_their_texts_name() {
        for (left, right, product, quotient) in [
            ("km", "h-1", "km/h", "km.h"),
            ("kg", "m.s-2", "N", "kg.s2/m"),
            ("mL", "mL", "mL2", "1"),
            ("[IU]", "L", "[IU].L", "[IU]/L"),
            ("10*3", "[pi]", "10*3.[pi]", "10*3/[pi]"),
            ("{cells}", "uL", "uL", "/uL"),
            ("mmol", "L", "mmol.L", "mmol/L"),
        ] {
            assert_eq!(unit(left).product(&unit(right)), Ok(unit(product)), "{left} {right}");
            assert_eq!(unit(left).quotient(&unit(right)), Ok(unit(quotient)), "{left} {right}");
        }
        for (text, exponent, power) in
            [("m", 3, "m3"), ("km/h", -2, "h2/km2"), ("s", 0, "1"), ("[pi]", 19, "[pi]19")]
        {
            assert_eq!(unit(text).power(exponent), Ok(unit(power)), "{text} {exponent}");
        }
        assert_eq!(Unit::one(), unit("1"));
    }

    #[test]
    fn a_quotient_is_the_product_with_the_reciprocal() {
        let texts = [
            "1",
            "m",
            "m127",
            "m-127",
            "kg.s-2",
            "[pi]10",
            "/[pi]10",
            "10*-3.mol/L",
            "[IU]",
            "Cel",
        ];
        for left in texts {
            for right in texts {
                let (left_unit, right_unit) = (unit(left), unit(right));
                assert_eq!(
                    left_unit.quotient(&right_unit),
                    right_unit.power(-1).and_then(|reciprocal| left_unit.product(&reciprocal)),
                    "{left} {right}"
                );
            }
        }
    }

    #[test]
    fn special_units_stand_in_no_product_quotient_or_power() {
        for special in ["Cel", "[pH]", "dB[W]", "%[slope]"] {
            assert_eq!(unit(special).product(&unit("m")), Err(UnitError::Special), "{special}");
            assert_eq!(unit("m").product(&unit(special)), Err(UnitError::Special), "{special}");
            assert_eq!(unit("m").quotient(&unit(special)), Err(UnitError::Special), "{special}");
            assert_eq!(unit(special).quotient(&unit("1")), Err(UnitError::Special), "{special}");
            for exponent in [-1, 0, 1, 2] {
                assert_eq!(unit(special).power(exponent), Err(UnitError::Special), "{special}");
            }
        }
    }

    #[test]
    fn a_dimension_writes_its_coherent_unit() {
        for (text, written) in [
            ("N", "kg.m.s-2"),
            ("g", "kg"),
            ("/g2", "kg-2"),
            ("mmol/L", "m-3"),
            ("km/h", "m.s-1"),
            ("Cel", "K"),
            ("[pH]", "m-3"),
            ("%", "1"),
            ("[iU]/mL", "[IU].m-3"),
            ("cd.sr", "cd.rad2"),
        ] {
            assert_eq!(unit(text).dimension().to_string(), written, "{text}");
        }
        assert_eq!(unit("km").dimension(), unit("m").dimension());
        assert_eq!(unit("Cel").dimension(), unit("K").dimension());
        assert_ne!(unit("m").dimension(), unit("s").dimension());
        assert_ne!(unit("[IU]").dimension(), unit("[CFU]").dimension());
    }

    #[test]
    fn the_scale_of_a_unit_is_its_shape() {
        for (text, scale) in [
            ("K", Scale::Ratio),
            ("m/s", Scale::Ratio),
            ("Cel", Scale::Affine),
            ("mCel", Scale::Affine),
            ("[degF]", Scale::Affine),
            ("[degRe]", Scale::Affine),
            ("[pH]", Scale::Logarithm),
            ("B", Scale::Logarithm),
            ("Np", Scale::Logarithm),
            ("dB[W]", Scale::Logarithm),
            ("[m/s2/Hz^(1/2)]", Scale::SquareRoot),
            ("%[slope]", Scale::Tangent),
        ] {
            assert_eq!(unit(text).scale(), scale, "{text}");
        }
    }

    #[test]
    fn the_coherent_unit_takes_kg_kelvin_or_the_special_unit_itself() {
        for (text, coherent) in [
            ("N", "kg.m.s-2"),
            ("mg", "kg"),
            ("mmol/L", "m-3"),
            ("uL", "m3"),
            ("[IU]/L", "[IU].m-3"),
            ("Cel", "K"),
            ("mCel", "K"),
            ("[degF]", "K"),
            ("[pH]", "[pH]"),
            ("dB[W]", "dB[W]"),
            ("%[slope]", "%[slope]"),
        ] {
            assert_eq!(unit(text).coherent(), unit(coherent), "{text}");
        }
        assert_eq!(unit("uL").convert(250.0, &unit("uL").coherent()), Ok(2.5e-7));
        assert_eq!(unit("mg").convert(250.0, &unit("mg").coherent()), Ok(2.5e-4));
        assert_eq!(unit("Cel").convert(37.0, &unit("Cel").coherent()), Ok(310.15));
    }

    #[test]
    fn the_step_of_a_scale_is_the_unit_of_a_difference() {
        for (text, step) in [
            ("K", Some("K")),
            ("km/h", Some("km/h")),
            ("Cel", Some("K")),
            ("mCel", Some("mK")),
            ("[degF]", Some("5.K/9")),
            ("[degRe]", Some("5.K/4")),
            ("[pH]", None),
            ("B", None),
            ("dB[W]", None),
            ("[m/s2/Hz^(1/2)]", None),
            ("%[slope]", None),
        ] {
            assert_eq!(unit(text).step(), step.map(unit), "{text}");
        }
        let kelvin = unit("K");
        for text in ["Cel", "mCel", "[degF]", "[degRe]"] {
            let (scale, step) = (unit(text), unit(text).step().unwrap());
            for (high, low) in [(100.0, 37.0), (212.0, -40.0), (0.5, 0.25)] {
                let difference =
                    scale.convert(high, &kelvin).unwrap() - scale.convert(low, &kelvin).unwrap();
                let expected = step.convert(high - low, &kelvin).unwrap();
                assert!(
                    (difference - expected).abs() <= 1e-9 * expected.abs(),
                    "{text} {high} {low}"
                );
            }
        }
    }

    #[test]
    fn a_square_root_squares_back() {
        for (text, root) in [
            ("km2", Some("km")),
            ("m2/9", Some("m/3")),
            ("m4.s-2", Some("m2.s-1")),
            ("1", Some("1")),
            ("[pi]2", Some("[pi]")),
            ("m", None),
            ("2.m2", None),
            ("[pi]", None),
            ("Cel", None),
            ("[pH]", None),
        ] {
            assert_eq!(unit(text).square_root(), root.map(unit), "{text}");
        }
        let prefixes = [""].into_iter().chain(PREFIXES.iter().map(|prefix| prefix.symbol));
        for atom in ATOMS.iter().filter(|atom| unit(atom.symbol).is_ratio_scale()) {
            let prefixes = prefixes.clone().take(if atom.metric { PREFIXES.len() + 1 } else { 1 });
            for prefix in prefixes {
                let text = format!("{prefix}{}", atom.symbol);
                let Ok(square) = unit(&text).power(2) else { continue };
                assert_eq!(square.square_root(), Some(unit(&text)), "{text}");
            }
        }
    }

    #[test]
    fn every_coherent_unit_on_a_ratio_scale_reads_back_from_its_dimension() {
        for atom in &ATOMS {
            if !matches!(unit(atom.symbol).scale(), Scale::Ratio | Scale::Affine) {
                continue;
            }
            let coherent = unit(atom.symbol).coherent();
            let written = coherent.dimension().to_string();
            assert_eq!(unit(&written), coherent, "{} {written}", atom.symbol);
            assert_eq!(Unit::validate_strict(&written), Ok(()), "{} {written}", atom.symbol);
        }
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
            assert_eq!(Unit::validate_strict(text), Ok(()), "{text}");
        }
        for text in [
            "m+2", "m02", "m-02", "m1", "m+1", "m01", "m0", "m-0", "m00", "(m)", "((m))",
            "((m.s))", "kg/(m)", "(10)", "({a})", "(m){a}", "m.s+2", "(m2).s",
        ] {
            assert_eq!(Unit::validate_strict(text), Err(ValidationError::NotStrict), "{text}");
        }
        assert_eq!(
            Unit::validate_strict("m.foo"),
            Err(ValidationError::Unit(UnitError::UnknownSymbol { start: 2, end: 5 }))
        );
        assert_eq!(unit("m+2"), unit("m2"));
    }
}
