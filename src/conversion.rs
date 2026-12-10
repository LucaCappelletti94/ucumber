//! Conversions of values between commensurable units.

use crate::{exact::Rational, special::Curve};

/// Why a value does not convert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ConversionError {
    /// The units measure different kinds of quantity.
    #[error("the units measure different kinds of quantity")]
    Incommensurable,
    /// The value is infinite or not a number.
    #[error("the value is not finite")]
    NotFinite,
    /// The value lies outside the domain of the function of a special unit,
    /// such as an amount of zero for `[pH]`.
    #[error("the value lies outside the domain of a special unit's function")]
    Domain,
    /// The converted value, or the argument of the function of a special unit
    /// on the way to it, lies beyond the range of `f64`.
    #[error("the value lies beyond the range of f64")]
    Range,
}

/// How a unit maps its values to quantities in the base units.
pub(crate) enum Map {
    /// `scale · value + offset`, computed exactly.
    Affine {
        /// The quantity of one.
        scale: Rational,
        /// The quantity of zero.
        offset: Rational,
    },
    /// `argument · curve⁻¹(prefix · value)`.
    Curve {
        /// The function.
        curve: Curve,
        /// The factor of the prefix.
        prefix: Rational,
        /// The quantity the function's result counts.
        argument: Rational,
    },
}

/// Converts a finite value between the maps of two commensurable units.
pub(crate) fn convert(value: f64, from: &Map, to: &Map) -> Result<f64, ConversionError> {
    let value = Rational::from_f64(value);
    if let (
        Map::Curve { curve, prefix, argument },
        Map::Curve { curve: target_curve, prefix: target_prefix, argument: target_argument },
    ) = (from, to)
        && curve == target_curve
        && argument == target_argument
    {
        if !curve.takes(&value) {
            return Err(ConversionError::Domain);
        }
        return round(value.mul(prefix).div(target_prefix));
    }
    let quantity = match from {
        Map::Affine { scale, offset } => scale.mul(&value).add(offset),
        Map::Curve { curve, prefix, argument } => {
            let counted = curve.inverse(round(value.mul(prefix))?)?;
            argument.mul(&Rational::from_f64(counted))
        }
    };
    match to {
        Map::Affine { scale, offset } => round(quantity.sub(offset).div(scale)),
        Map::Curve { curve, prefix, argument } => {
            round(curve.forward(quantity.div(argument))?.div(prefix))
        }
    }
}

/// The nearest `f64`.
fn round(rational: Rational) -> Result<f64, ConversionError> {
    rational.into_f64().ok_or(ConversionError::Range)
}

#[cfg(test)]
mod tests {
    use num_bigint::BigInt;
    use num_rational::BigRational;
    use num_traits::ToPrimitive;

    use super::ConversionError;
    use crate::Unit;

    fn convert(value: f64, from: &str, to: &str) -> Result<f64, ConversionError> {
        from.parse::<Unit>().unwrap().convert(value, &to.parse::<Unit>().unwrap())
    }

    fn assert_converts(value: f64, from: &str, to: &str, expected: f64) {
        let converted = convert(value, from, to).unwrap();
        assert_eq!(converted.to_bits(), expected.to_bits(), "{value} {from} to {to}: {converted}");
    }

    fn assert_near(value: f64, from: &str, to: &str, expected: f64) {
        let converted = convert(value, from, to).unwrap();
        assert!(
            (converted - expected).abs() <= expected.abs() * 4.0 * f64::EPSILON,
            "{value} {from} to {to}: {converted}"
        );
    }

    fn rational(numerator: &str, denominator: &str) -> BigRational {
        BigRational::new(numerator.parse().unwrap(), denominator.parse().unwrap())
    }

    #[test]
    fn ratio_units_convert_with_one_rounding() {
        assert_converts(250.0, "uL", "m3", 2.5e-7);
        assert_converts(1.0, "[in_i]", "cm", 2.54);
        assert_converts(1500.0, "m", "km", 1.5);
        assert_converts(1.0, "[lb_av]", "kg", 0.453_592_37);
        assert_converts(1.0, "N", "kg.m/s2", 1.0);
        assert_converts(-0.0, "m", "km", -0.0);
        assert_converts(1.0, "[iU]", "[IU]", 1.0);
    }

    #[test]
    fn factors_of_four_thousand_bits_match_exact_rounding() {
        let pi = rational("31415926535897932384626433832795028841971693993751058209749445923", "1")
            / BigRational::from_integer(BigInt::from(10).pow(64));
        let ten = BigRational::from_integer(BigInt::from(10));
        let zero = BigRational::from_integer(BigInt::from(0));
        let pi18 = pi.pow(18) / ten.pow(80);
        let freezing = rational("27315", "100");
        let pairs = [
            ("[pi]18.10*-80", "[pi]-18.10*80", pi.pow(36) / ten.pow(160), zero.clone()),
            ("[pi]-18.10*80", "[pi]18.10*-80", ten.pow(160) / pi.pow(36), zero.clone()),
            ("10*127.10*127.10*127", "1", ten.pow(381), zero.clone()),
            ("1", "10*127.10*127.10*127", ten.pow(-381), zero.clone()),
            ("K.[pi]18.10*-80", "K", pi18.clone(), zero),
            ("K.[pi]18.10*-80", "yCel", &pi18 * ten.pow(24), -&freezing * ten.pow(24)),
            ("YCel", "K.[pi]18.10*-80", ten.pow(24) / &pi18, &freezing / &pi18),
        ];
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut values = vec![1.0, -1.0, 0.1, 1e-300, 5e-324, f64::MAX, 1e300];
        while values.len() < 300 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let value = f64::from_bits(state);
            if value.is_finite() {
                values.push(value);
            }
        }
        for (from, to, scale, offset) in &pairs {
            for value in &values {
                let exact = BigRational::from_float(*value).unwrap() * scale + offset;
                let expected = exact.to_f64().unwrap();
                let converted = convert(*value, from, to);
                if expected.is_infinite() {
                    assert_eq!(converted, Err(ConversionError::Range), "{value:e} {from}");
                } else {
                    assert_eq!(
                        converted.unwrap().to_bits(),
                        expected.to_bits(),
                        "{value:e} {from}"
                    );
                }
            }
        }
    }

    #[test]
    fn temperatures_convert_exactly() {
        assert_converts(37.0, "Cel", "K", 310.15);
        assert_converts(0.0, "K", "Cel", -273.15);
        assert_converts(-40.0, "[degF]", "Cel", -40.0);
        assert_converts(32.0, "[degF]", "K", 273.15);
        assert_converts(100.0, "Cel", "[degF]", 212.0);
        assert_converts(80.0, "[degRe]", "Cel", 100.0);
        assert_converts(1500.0, "mCel", "Cel", 1.5);
        assert_converts(9.0, "[degR]", "K", 5.0);
        let below = (rational("27315", "100") - BigRational::from_float(273.15).unwrap()).to_f64();
        assert_converts(-273.15, "Cel", "K", below.unwrap());
        let fahrenheit = BigRational::from_float(98.6).unwrap();
        let expected =
            (fahrenheit - BigRational::from_integer(BigInt::from(32))) * rational("5", "9");
        assert_converts(98.6, "[degF]", "Cel", expected.to_f64().unwrap());
    }

    #[test]
    fn special_units_convert_through_their_functions() {
        assert_converts(7.0, "[pH]", "mol/L", 1e-7);
        assert_near(1e-7, "mol/L", "[pH]", 7.0);
        assert_converts(1.0, "B", "dB", 10.0);
        assert_converts(3.0, "dB", "B", 0.3);
        assert_near(1.0, "Np", "B", core::f64::consts::LOG10_E);
        assert_converts(30.0, "dB[W]", "W", 1000.0);
        assert_near(1000.0, "W", "dB[W]", 30.0);
        assert_near(2.0, "[hp'_C]", "1", 1e-4);
        assert_near(1e-6, "1", "[hp'_M]", 2.0);
        assert_near(100.0, "%[slope]", "deg", 45.0);
        assert_near(45.0, "deg", "%[slope]", 100.0);
        assert_converts(37.0, "%[slope]", "[p'diop]", 37.0);
        assert_converts(4.0, "m2/s3", "[m/s2/Hz^(1/2)]", 2.0);
        assert_converts(3.0, "bit_s", "1", 8.0);
    }

    #[test]
    fn functions_take_amounts_beyond_the_normal_range_exactly() {
        assert_near(5e-324, "umol/L", "[pH]", 329.306_215_343_115_8);
        assert_near(1e-310, "umol/L", "[pH]", 316.0);
        assert_near(1e-310, "pW", "B[kW]", -325.0);
        assert_near(1.0, "10*-127.10*-127.10*-127", "B", -381.0);
        assert_near(1e-300, "um2/s3", "[m/s2/Hz^(1/2)]", 1e-156);
    }

    #[test]
    fn values_outside_a_function_or_the_range_are_refused() {
        assert_eq!(convert(1.0, "m", "s"), Err(ConversionError::Incommensurable));
        assert_eq!(convert(1.0, "Cel", "[pH]"), Err(ConversionError::Incommensurable));
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(convert(value, "m", "km"), Err(ConversionError::NotFinite));
        }
        assert_eq!(convert(0.0, "mol/L", "[pH]"), Err(ConversionError::Domain));
        assert_eq!(convert(-1.0, "mol/L", "[pH]"), Err(ConversionError::Domain));
        assert_eq!(convert(-1.0, "[m/s2/Hz^(1/2)]", "m2/s3"), Err(ConversionError::Domain));
        assert_eq!(convert(-400.0, "[pH]", "mol/L"), Err(ConversionError::Range));
        assert_eq!(convert(1.0, "10*127.10*127.10*127", "1"), Err(ConversionError::Range));
        assert_converts(1.0, "10*-127.10*-127.10*-127", "1", 0.0);
        assert_eq!(
            convert(-1.0, "[m/s2/Hz^(1/2)]", "[m/s2/Hz^(1/2)]"),
            Err(ConversionError::Domain)
        );
    }
}
