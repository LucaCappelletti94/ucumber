//! The functions of the special units (§21), which the table names and only the
//! prose of the specification defines.

use crate::{conversion::ConversionError, lookup::Function};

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
    /// The value of the function at `x`.
    pub(crate) fn forward(self, x: f64) -> Result<f64, ConversionError> {
        match self {
            Self::Tangent => Ok(100.0 * libm::tan(x)),
            Self::Logarithm { base, multiplier } => {
                if x <= 0.0 {
                    return Err(ConversionError::Domain);
                }
                Ok(f64::from(multiplier) * base.logarithm(x))
            }
            Self::SquareRoot => {
                if x < 0.0 {
                    return Err(ConversionError::Domain);
                }
                Ok(libm::sqrt(x))
            }
        }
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
