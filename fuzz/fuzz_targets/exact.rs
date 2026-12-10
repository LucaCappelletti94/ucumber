//! Conversions with a known exact result round it once to the nearest `f64`,
//! between powers of one metric atom under any two prefixes, between products
//! or quotients of two such powers, between their square roots, and between
//! the temperature scales. A product or a quotient equals the unit its text
//! reads as, or fails alike, and a square root squares back.

#![no_main]

use libfuzzer_sys::fuzz_target;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use ucumber::{ConversionError, Unit, UnitError};

/// The prefixes as a base and a power, the empty prefix first.
const PREFIXES: [(&str, u8, i32); 25] = [
    ("", 10, 0),
    ("Y", 10, 24),
    ("Z", 10, 21),
    ("E", 10, 18),
    ("P", 10, 15),
    ("T", 10, 12),
    ("G", 10, 9),
    ("M", 10, 6),
    ("k", 10, 3),
    ("h", 10, 2),
    ("da", 10, 1),
    ("d", 10, -1),
    ("c", 10, -2),
    ("m", 10, -3),
    ("u", 10, -6),
    ("n", 10, -9),
    ("p", 10, -12),
    ("f", 10, -15),
    ("a", 10, -18),
    ("z", 10, -21),
    ("y", 10, -24),
    ("Ki", 2, 10),
    ("Mi", 2, 20),
    ("Gi", 2, 30),
    ("Ti", 2, 40),
];

/// Metric atoms on a ratio scale.
const ATOMS: [&str; 37] = [
    "m", "g", "s", "rad", "sr", "cd", "mol", "Hz", "N", "Pa", "J", "W", "A", "V", "F", "Ohm", "S",
    "Wb", "T", "H", "lm", "lx", "Bq", "Gy", "Sv", "L", "l", "ar", "t", "bar", "u", "eV", "pc",
    "bit", "By", "K", "C",
];

/// A fraction as its numerator and denominator.
type Fraction = (i64, i64);

/// Temperature scales, with the offset and the scale of
/// `kelvin = (value + offset) · scale`.
const TEMPERATURES: [(&str, Fraction, Fraction); 7] = [
    ("K", (0, 1), (1, 1)),
    ("mK", (0, 1), (1, 1000)),
    ("kK", (0, 1), (1000, 1)),
    ("Cel", (27315, 100), (1, 1)),
    ("[degF]", (45967, 100), (5, 9)),
    ("[degR]", (0, 1), (5, 9)),
    ("[degRe]", (21852, 100), (5, 4)),
];

/// A unit with its text and the exact scale of its prefix raised to its
/// power.
type Operand = (String, Unit, BigRational);

/// Whether the second power divides the first, then its prefixes, its atom
/// and its exponent.
type Second = (bool, u8, u8, u8, i8);

fn fraction((numerator, denominator): Fraction) -> BigRational {
    BigRational::new(numerator.into(), denominator.into())
}

/// The square root of a positive ratio, if it is the square of one.
fn square_root(ratio: &BigRational) -> Option<BigRational> {
    let (numerator, denominator) = (ratio.numer().sqrt(), ratio.denom().sqrt());
    let square =
        &numerator * &numerator == *ratio.numer() && &denominator * &denominator == *ratio.denom();
    square.then(|| BigRational::new(numerator, denominator))
}

/// `base` raised to `power`.
fn power(base: u8, power: i32) -> BigRational {
    let magnitude = BigRational::from_integer(BigInt::from(base).pow(power.unsigned_abs()));
    if power < 0 { magnitude.recip() } else { magnitude }
}

fn unit(text: &str) -> Unit {
    text.parse().unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// Checks a conversion of `value` against its exact result. A result that
/// rounds to zero takes `zero`, as `num-rational` drops the sign of an exact
/// zero.
fn check(converted: Result<f64, ConversionError>, value: f64, zero: f64, exact: BigRational) {
    let expected = match exact.to_f64() {
        Some(expected) if expected.is_infinite() => {
            assert_eq!(converted, Err(ConversionError::Range), "{value:e}");
            return;
        }
        Some(expected) if expected == 0.0 && exact.is_zero() => zero,
        Some(expected) => expected,
        None => unreachable!("{exact} has no f64"),
    };
    let converted = converted.unwrap_or_else(|error| panic!("{value:e}: {error}"));
    assert_eq!(
        converted.to_bits(),
        expected.to_bits(),
        "{value:e} gave {converted:e}, not {expected:e}"
    );
}

/// A power of a metric atom under two prefixes, unless the factor or the
/// exponents pass their limits.
fn powers(from: u8, to: u8, atom: u8, exponent: i8) -> Option<[Operand; 2]> {
    let atom = ATOMS[usize::from(atom) % ATOMS.len()];
    let (from_prefix, from_base, from_power) = PREFIXES[usize::from(from) % PREFIXES.len()];
    let (to_prefix, to_base, to_power) = PREFIXES[usize::from(to) % PREFIXES.len()];
    let exponent = exponent.max(-127);
    let (from_text, to_text) =
        (format!("{from_prefix}{atom}{exponent}"), format!("{to_prefix}{atom}{exponent}"));
    let (from, to) = match (from_text.parse::<Unit>(), to_text.parse::<Unit>()) {
        (Ok(from), Ok(to)) => (from, to),
        // The factor or the base exponents of the atom raised to the power may
        // pass their limits.
        (Err(UnitError::Factor | UnitError::Exponent), _)
        | (_, Err(UnitError::Factor | UnitError::Exponent)) => return None,
        (Err(error), _) | (_, Err(error)) => panic!("{from_text} or {to_text}: {error}"),
    };
    let exponent = i32::from(exponent);
    let (from_ratio, to_ratio) =
        (power(from_base, from_power * exponent), power(to_base, to_power * exponent));
    Some([(from_text, from, from_ratio), (to_text, to, to_ratio)])
}

/// The product or the quotient of two units, checked against the unit its
/// text reads as, with the exact ratio of the result unless a limit is
/// passed.
fn combine(
    quotient: bool,
    (left_text, left, left_ratio): Operand,
    (right_text, right, right_ratio): Operand,
) -> Option<(Unit, BigRational)> {
    let (text, combined, ratio) = if quotient {
        (format!("{left_text}/{right_text}"), left.quotient(&right), left_ratio / right_ratio)
    } else {
        (format!("{left_text}.{right_text}"), left.product(&right), left_ratio * right_ratio)
    };
    assert_eq!(combined, text.parse(), "{text}");
    match combined {
        Ok(combined) => Some((combined, ratio)),
        Err(UnitError::Factor | UnitError::Exponent) => None,
        Err(error) => panic!("{text}: {error}"),
    }
}

fuzz_target!(|input: (bool, u8, u8, u8, i8, f64, Option<Second>)| {
    let (temperature, from, to, atom, exponent, value, other) = input;
    let Some(exact) = BigRational::from_float(value) else { return };
    if temperature {
        let (from_text, from_offset, from_scale) =
            TEMPERATURES[usize::from(from) % TEMPERATURES.len()];
        let (to_text, to_offset, to_scale) = TEMPERATURES[usize::from(to) % TEMPERATURES.len()];
        let kelvin = (exact + fraction(from_offset)) * fraction(from_scale);
        let converted = unit(from_text).convert(value, &unit(to_text));
        // Ratio scales keep the sign of zero, and offsets cancel to positive
        // zero.
        let zero = if from_offset.0 == 0 && to_offset.0 == 0 { value * 0.0 } else { 0.0 };
        check(converted, value, zero, kelvin / fraction(to_scale) - fraction(to_offset));
        return;
    }
    let Some([from, to]) = powers(from, to, atom, exponent) else { return };
    let ((from, from_ratio), (to, to_ratio)) = match other {
        None => ((from.1, from.2), (to.1, to.2)),
        Some((quotient, other_from, other_to, other_atom, other_exponent)) => {
            let Some([other_from, other_to]) =
                powers(other_from, other_to, other_atom, other_exponent)
            else {
                return;
            };
            let (Some(from), Some(to)) =
                (combine(quotient, from, other_from), combine(quotient, to, other_to))
            else {
                return;
            };
            (from, to)
        }
    };
    let ratio = from_ratio / to_ratio;
    for operand in [&from, &to] {
        if let Ok(square) = operand.power(2) {
            assert_eq!(square.square_root().as_ref(), Some(operand), "{operand}");
        }
        if let Some(root) = operand.square_root() {
            assert_eq!(root.power(2).as_ref(), Ok(operand), "{operand}");
        }
    }
    if let (Some(from_root), Some(to_root)) = (from.square_root(), to.square_root()) {
        let root = square_root(&ratio).unwrap_or_else(|| panic!("{from} to {to} is {ratio}"));
        check(from_root.convert(value, &to_root), value, value * 0.0, exact.clone() * root);
    }
    check(from.convert(value, &to), value, value * 0.0, exact * ratio);
});
