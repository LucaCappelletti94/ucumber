//! The functions of the special units (§21), which the table names and only the
//! prose of the specification defines.

use crate::{conversion::ConversionError, exact::Rational, lookup::Function};

/// How the values of a special unit count the quantity of its argument.
pub(crate) enum Shape {
    /// `x - hundredths / 100`, where `x` counts the argument.
    Affine {
        /// The value of the argument's zero, in hundredths.
        hundredths: u64,
    },
    /// A function computed in `f64`.
    Curve(Curve),
}

/// A function of a special unit computed in `f64`, with `libm`, whose results
/// are the same on every target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Curve {
    /// `100 tan x`, of the angle `x` in radians whatever the argument (M4).
    Tangent,
    /// `multiplier · log_base x`.
    Logarithm {
        /// The base.
        base: Base,
        /// The multiplier.
        multiplier: i8,
    },
    /// `√x`.
    SquareRoot,
}

/// The base of a logarithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Base {
    /// 2.
    Two,
    /// e.
    E,
    /// 10.
    Ten,
    /// 100.
    Hundred,
    /// 1000.
    Thousand,
    /// 50000.
    FiftyThousand,
}

impl Function {
    /// The shape of the function.
    pub(crate) fn shape(self) -> Shape {
        let logarithm = |base, multiplier| Shape::Curve(Curve::Logarithm { base, multiplier });
        match self {
            Self::Celsius => Shape::Affine { hundredths: 27_315 },
            Self::Fahrenheit => Shape::Affine { hundredths: 45_967 },
            Self::Reaumur => Shape::Affine { hundredths: 21_852 },
            Self::TangentTimes100 => Shape::Curve(Curve::Tangent),
            Self::HomeopathicDecimal | Self::PotentialOfHydrogen => logarithm(Base::Ten, -1),
            Self::HomeopathicCentesimal => logarithm(Base::Hundred, -1),
            Self::HomeopathicMillesimal => logarithm(Base::Thousand, -1),
            Self::HomeopathicQuintamillesimal => logarithm(Base::FiftyThousand, -1),
            Self::NaturalLogarithm => logarithm(Base::E, 1),
            Self::DecimalLogarithm => logarithm(Base::Ten, 1),
            Self::DecimalLogarithmTimes2 => logarithm(Base::Ten, 2),
            Self::SquareRoot => Shape::Curve(Curve::SquareRoot),
            Self::BinaryLogarithm => logarithm(Base::Two, 1),
        }
    }
}

impl Curve {
    /// The value of the function at `x`. An `x` beyond the normal `f64`s
    /// enters a logarithm or a square root as `y · 2^k`, with `y` near 1.
    pub(crate) fn forward(self, x: Rational) -> Result<Rational, ConversionError> {
        match self {
            Self::Tangent => {
                let x = x.into_f64().ok_or(ConversionError::Range)?;
                Ok(Rational::from_f64(100.0 * libm::tan(x)))
            }
            Self::Logarithm { base, multiplier } => {
                if x.is_negative() || x.is_zero() {
                    return Err(ConversionError::Domain);
                }
                let (y, k) = split(x)?;
                let x = libm::scalbn(y, k);
                let logarithm = if x.is_normal() {
                    base.logarithm(x)
                } else {
                    base.logarithm(y) + f64::from(k) * base.logarithm(2.0)
                };
                Ok(Rational::from_f64(f64::from(multiplier) * logarithm))
            }
            Self::SquareRoot => {
                if x.is_negative() {
                    return Err(ConversionError::Domain);
                }
                if x.is_zero() {
                    return Ok(x);
                }
                let (y, k) = split(x)?;
                let x = libm::scalbn(y, k);
                if x.is_normal() {
                    return Ok(Rational::from_f64(libm::sqrt(x)));
                }
                let odd = k & 1;
                let root = libm::sqrt(libm::scalbn(y, odd));
                Ok(Rational::from_f64(root).scale(i64::from(k.wrapping_sub(odd) >> 1)))
            }
        }
    }

    /// Whether the function takes the value `y`.
    pub(crate) fn takes(self, y: &Rational) -> bool {
        self != Self::SquareRoot || !y.is_negative()
    }

    /// The `x` at which the function takes the value `y`.
    pub(crate) fn inverse(self, y: f64) -> Result<f64, ConversionError> {
        let x = match self {
            Self::Tangent => libm::atan(y / 100.0),
            Self::Logarithm { base, multiplier } => base.power(y / f64::from(multiplier)),
            Self::SquareRoot => {
                if y < 0.0 {
                    return Err(ConversionError::Domain);
                }
                y * y
            }
        };
        if x.is_finite() { Ok(x) } else { Err(ConversionError::Range) }
    }
}

/// `(y, k)` such that a nonzero `x` is `y · 2^k` up to the rounding of `y`,
/// which lies between 1/2 and 2.
fn split(x: Rational) -> Result<(f64, i32), ConversionError> {
    let (y, k) = x.split().ok_or(ConversionError::Range)?;
    Ok((y, i32::try_from(k).map_err(|_| ConversionError::Range)?))
}

impl Base {
    /// The logarithm of a positive `x`.
    fn logarithm(self, x: f64) -> f64 {
        match self {
            Self::Two => libm::log2(x),
            Self::E => libm::log(x),
            Self::Ten => libm::log10(x),
            Self::Hundred => libm::log10(x) / 2.0,
            Self::Thousand => libm::log10(x) / 3.0,
            Self::FiftyThousand => libm::log(x) / libm::log(50_000.0),
        }
    }

    /// The base to the power `exponent`.
    fn power(self, exponent: f64) -> f64 {
        match self {
            Self::Two => libm::exp2(exponent),
            Self::E => libm::exp(exponent),
            Self::Ten => libm::exp10(exponent),
            Self::Hundred => libm::pow(100.0, exponent),
            Self::Thousand => libm::pow(1000.0, exponent),
            Self::FiftyThousand => libm::pow(50_000.0, exponent),
        }
    }
}
