//! Signed rational numbers wide enough to convert a value exactly, rounded once
//! to the nearest `f64`.

use crate::{natural::Natural, ratio::Ratio};

/// The limbs of a term of a conversion. A term is at most the product of a
/// significand below 2^53 and two factor terms below 2^4096 each, so below
/// 2^8245. A sum with the offset of a temperature also shifts by up to 1074
/// bits, but then one factor term at most reaches 2^4096, and at most two terms
/// of the temperature, each below 2^100, take part, so below 2^5500. Rounding
/// shifts a term by at most 126 more bits, which stays below 2^8320.
const LIMBS: usize = 130;

/// A natural number of a conversion.
type Wide = Natural<LIMBS>;

/// The exponent of the lowest bit of the smallest subnormal `f64`.
const LOWEST_EXPONENT: i64 = -1074;

/// The bits of the fraction of an `f64`.
const FRACTION_BITS: u32 = 52;

/// The mask of the fraction of an `f64`.
const FRACTION: u64 = (1 << FRACTION_BITS) - 1;

/// The largest biased exponent of a finite `f64`.
const LARGEST_BIASED_EXPONENT: i64 = 2046;

/// The bias of the exponent of an `f64`, counted from the lowest bit of the
/// significand.
const BIAS: i64 = 1075;

/// The sign bit of an `f64`.
const SIGN: u64 = 1 << 63;

/// `±numerator / denominator · 2^exponent`, with a nonzero denominator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rational {
    negative: bool,
    numerator: Wide,
    denominator: Wide,
    exponent: i64,
}

impl Rational {
    /// Zero.
    pub(crate) fn zero() -> Self {
        Self::from_fraction(0, 1)
    }

    /// `numerator / denominator`, for a nonzero denominator.
    pub(crate) fn from_fraction(numerator: u64, denominator: u64) -> Self {
        Self {
            negative: false,
            numerator: Wide::from_u64(numerator),
            denominator: Wide::from_u64(denominator),
            exponent: 0,
        }
    }

    /// A factor.
    pub(crate) fn from_ratio(ratio: &Ratio) -> Self {
        Self {
            negative: false,
            numerator: ratio.numerator(),
            denominator: ratio.denominator(),
            exponent: 0,
        }
    }

    /// A finite value, exactly.
    pub(crate) fn from_f64(value: f64) -> Self {
        let (negative, significand, exponent) = parts(value);
        Self {
            negative,
            numerator: Wide::from_u64(significand),
            denominator: Wide::from_u64(1),
            exponent,
        }
    }

    /// Whether the number is zero.
    pub(crate) fn is_zero(&self) -> bool {
        self.numerator.is_zero()
    }

    /// Whether the number lies below zero.
    pub(crate) fn is_negative(&self) -> bool {
        self.negative && !self.is_zero()
    }

    /// The number times `2^power`.
    pub(crate) fn scale(self, power: i64) -> Self {
        Self { exponent: self.exponent.saturating_add(power), ..self }
    }

    /// `(y, k)` such that the number is `y · 2^k` up to the rounding of `y`,
    /// the nearest `f64` between 1/2 and 2, for a nonzero number.
    pub(crate) fn split(self) -> Option<(f64, i64)> {
        let difference =
            i64::from(self.numerator.bits()).wrapping_sub(i64::from(self.denominator.bits()));
        let power = self.exponent.saturating_add(difference);
        Some((Self { exponent: difference.wrapping_neg(), ..self }.into_f64()?, power))
    }

    /// The product.
    pub(crate) fn mul(&self, other: &Self) -> Self {
        Self {
            negative: self.negative != other.negative,
            numerator: self.numerator.wrapping_mul(&other.numerator),
            denominator: self.denominator.wrapping_mul(&other.denominator),
            exponent: self.exponent.saturating_add(other.exponent),
        }
    }

    /// The quotient by a nonzero number.
    pub(crate) fn div(&self, other: &Self) -> Self {
        Self {
            negative: self.negative != other.negative,
            numerator: self.numerator.wrapping_mul(&other.denominator),
            denominator: self.denominator.wrapping_mul(&other.numerator),
            exponent: self.exponent.saturating_sub(other.exponent),
        }
    }

    /// The sum.
    pub(crate) fn add(self, other: &Self) -> Self {
        let negative = other.negative;
        self.sum(other, negative)
    }

    /// The difference.
    pub(crate) fn sub(self, other: &Self) -> Self {
        let negative = !other.negative;
        self.sum(other, negative)
    }

    /// The sum with `other`, taken with the sign `other_negative`.
    fn sum(self, other: &Self, other_negative: bool) -> Self {
        if other.is_zero() {
            return self;
        }
        if self.is_zero() {
            return Self { negative: other_negative, ..other.clone() };
        }
        let exponent = self.exponent.min(other.exponent);
        let mut left = self.numerator.wrapping_mul(&other.denominator);
        left.shift_left(distance(self.exponent, exponent));
        let mut right = other.numerator.wrapping_mul(&self.denominator);
        right.shift_left(distance(other.exponent, exponent));
        let (negative, numerator) = if self.negative == other_negative {
            left.add(&right);
            (self.negative, left)
        } else if left >= right {
            left.subtract(&right);
            (self.negative, left)
        } else {
            right.subtract(&left);
            (other_negative, right)
        };
        Self {
            negative: negative && !numerator.is_zero(),
            numerator,
            denominator: self.denominator.wrapping_mul(&other.denominator),
            exponent,
        }
    }

    /// The nearest `f64`, ties to even, unless the magnitude rounds beyond the
    /// largest finite `f64`. Zero keeps its sign.
    pub(crate) fn into_f64(self) -> Option<f64> {
        let sign = if self.negative { SIGN } else { 0 };
        if self.is_zero() {
            return Some(f64::from_bits(sign));
        }
        let Self { mut numerator, mut denominator, exponent, .. } = self;
        // The quotient numerator / denominator lies between 2^(difference - 1)
        // and 2^(difference + 1), so shifting it by 63 - difference puts it
        // between 2^62 and 2^64.
        let difference = i64::from(numerator.bits()).wrapping_sub(i64::from(denominator.bits()));
        let shift = 63_i64.wrapping_sub(difference);
        if shift >= 0 {
            numerator.shift_left(distance(shift, 0));
        } else {
            denominator.shift_left(distance(shift, 0));
        }
        let (quotient, inexact) = divide(numerator, denominator);
        round(sign, quotient, inexact, exponent.saturating_sub(shift))
    }
}

/// The sign, the significand and the exponent of the lowest bit of the
/// significand of a finite value.
fn parts(value: f64) -> (bool, u64, i64) {
    let bits = value.to_bits();
    let biased = i64::try_from((bits & !SIGN) >> FRACTION_BITS).unwrap_or_default();
    let fraction = bits & FRACTION;
    let (significand, exponent) = if biased == 0 {
        (fraction, LOWEST_EXPONENT)
    } else {
        (fraction | (1 << FRACTION_BITS), biased.wrapping_sub(BIAS))
    };
    (value.is_sign_negative(), significand, exponent)
}

/// A finite value times `numerator / denominator`, for a nonzero
/// denominator, rounded once to the nearest `f64` as [`Rational::into_f64`]
/// rounds the exact product. The product of the significand and the
/// numerator stays below 2^117, so the division runs in `u128`.
pub(crate) fn scale(value: f64, numerator: u64, denominator: u64) -> Option<f64> {
    let (negative, significand, exponent) = parts(value);
    let sign = if negative { SIGN } else { 0 };
    let mut dividend = u128::from(significand).wrapping_mul(u128::from(numerator));
    if dividend == 0 {
        return Some(f64::from_bits(sign));
    }
    let mut divisor = u128::from(denominator);
    // As in `Rational::into_f64`, the shift puts the quotient between 2^62
    // and 2^64.
    let difference =
        i64::from(divisor.leading_zeros()).wrapping_sub(i64::from(dividend.leading_zeros()));
    let shift = 63_i64.wrapping_sub(difference);
    if shift >= 0 {
        dividend <<= distance(shift, 0);
    } else {
        divisor <<= distance(shift, 0);
    }
    let quotient = u64::try_from(dividend.checked_div(divisor)?).ok()?;
    let inexact = dividend.checked_rem(divisor)? != 0;
    round(sign, quotient, inexact, exponent.saturating_sub(shift))
}

/// The distance between two exponents, as a shift.
fn distance(left: i64, right: i64) -> u32 {
    u32::try_from(left.abs_diff(right)).unwrap_or(u32::MAX)
}

/// The quotient of a dividend below 2^64 times the divisor, and whether a
/// remainder is left. Once both are shifted until the highest limb of the
/// divisor has its top bit set, the two highest limbs of the dividend over
/// that limb exceed the quotient by at most two (Knuth, Algorithm D).
fn divide(mut dividend: Wide, mut divisor: Wide) -> (u64, bool) {
    let normalization = divisor.limbs().last().map_or(0, |top| top.leading_zeros());
    dividend.shift_left(normalization);
    divisor.shift_left(normalization);
    let length = divisor.limbs().len();
    let top = divisor.limbs().last().copied().unwrap_or(1);
    let high = dividend.limbs().get(length).copied().unwrap_or(0);
    let low = dividend.limbs().get(length.saturating_sub(1)).copied().unwrap_or(0);
    let pair = (u128::from(high) << u64::BITS) | u128::from(low);
    let mut estimate = pair
        .checked_div(u128::from(top))
        .and_then(|estimate| u64::try_from(estimate).ok())
        .unwrap_or(u64::MAX);
    let mut product = divisor.wrapping_mul(&Wide::from_u64(estimate));
    while product > dividend {
        estimate = estimate.saturating_sub(1);
        product.subtract(&divisor);
    }
    dividend.subtract(&product);
    (estimate, !dividend.is_zero())
}

/// The `f64` nearest to `quotient · 2^exponent`, ties to even, where an
/// inexact quotient stands for a number a little above it.
fn round(sign: u64, quotient: u64, inexact: bool, exponent: i64) -> Option<f64> {
    let top = exponent.saturating_add(i64::from(63_u32.saturating_sub(quotient.leading_zeros())));
    let lowest = top.saturating_sub(i64::from(FRACTION_BITS)).max(LOWEST_EXPONENT);
    let dropped = distance(lowest, exponent);
    // A quotient below 2^64 then lies below half the lowest kept bit.
    if dropped > 65 {
        return Some(f64::from_bits(sign));
    }
    let wide = u128::from(quotient);
    let mut kept = wide >> dropped;
    let rest = wide & (1_u128 << dropped).wrapping_sub(1);
    let half = 1 << dropped.saturating_sub(1);
    if rest > half || (rest == half && (inexact || kept & 1 == 1)) {
        kept = kept.saturating_add(1);
    }
    let kept = u64::try_from(kept).ok()?;
    let bits = if kept >> FRACTION_BITS == 0 {
        kept
    } else {
        // A carry into bit 53 moves the leading bit up one place.
        let carry = kept >> (FRACTION_BITS + 1);
        let biased = lowest.saturating_add(BIAS).saturating_add(i64::try_from(carry).ok()?);
        if biased > LARGEST_BIASED_EXPONENT {
            return None;
        }
        (u64::try_from(biased).ok()? << FRACTION_BITS) | ((kept >> carry) & FRACTION)
    };
    Some(f64::from_bits(sign | bits))
}

#[cfg(test)]
mod tests {
    use num_bigint::{BigInt, BigUint, Sign};
    use num_rational::BigRational;
    use num_traits::{ToPrimitive, Zero};

    use super::{Rational, Wide, scale};

    fn big(value: f64) -> BigRational {
        BigRational::from_float(value).unwrap_or_else(BigRational::zero)
    }

    fn unsigned(natural: &Wide) -> BigInt {
        let magnitude =
            natural.limbs().iter().rev().fold(BigUint::zero(), |big, limb| (big << 64) + limb);
        BigInt::from_biguint(Sign::Plus, magnitude)
    }

    fn exact(rational: &Rational) -> BigRational {
        let magnitude =
            BigRational::new(unsigned(&rational.numerator), unsigned(&rational.denominator))
                * BigRational::from_integer(BigInt::from(2))
                    .pow(i32::try_from(rational.exponent).unwrap());
        if rational.negative { -magnitude } else { magnitude }
    }

    /// Deterministic finite values over the whole range, with the edges.
    fn values() -> Vec<f64> {
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut values = vec![
            0.0,
            1.0,
            0.1,
            1.0 / 3.0,
            2.5,
            f64::MAX,
            f64::MIN_POSITIVE,
            5e-324,
            f64::MIN_POSITIVE - 5e-324,
            1e300,
            1e-300,
        ];
        while values.len() < 150 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let value = f64::from_bits(state);
            if value.is_finite() {
                values.push(value);
            }
        }
        let negated: Vec<f64> = values.iter().map(|value| -value).collect();
        values.extend(negated);
        values
    }

    /// `numerator / denominator` with the 64 limbs of a factor term each.
    fn wide(numerator: &BigInt, denominator: &BigInt) -> (Rational, BigRational) {
        let mut rational = Rational::from_fraction(1, 1);
        rational.numerator = Wide::from_limbs(&numerator.to_u64_digits().1).unwrap();
        rational.denominator = Wide::from_limbs(&denominator.to_u64_digits().1).unwrap();
        (rational, BigRational::new(numerator.clone(), denominator.clone()))
    }

    #[test]
    fn a_scaled_value_rounds_like_the_exact_product() {
        let terms = [
            1,
            2,
            3,
            7,
            127,
            1000,
            5000,
            1 << 63,
            10_000_000_000_000_000_000,
            u64::MAX - 1,
            u64::MAX,
        ];
        for value in values() {
            for numerator in terms {
                for denominator in terms {
                    let exact = Rational::from_f64(value)
                        .mul(&Rational::from_fraction(numerator, denominator))
                        .into_f64();
                    assert_eq!(
                        scale(value, numerator, denominator).map(f64::to_bits),
                        exact.map(f64::to_bits),
                        "{value} {numerator}/{denominator}"
                    );
                }
            }
        }
    }

    #[test]
    fn products_and_quotients_round_once_like_exact_arithmetic() {
        let largest: BigInt = (BigInt::from(1) << 4096) - 1;
        let pi = BigInt::parse_bytes(
            b"31415926535897932384626433832795028841971693993751058209749445923",
            10,
        )
        .unwrap();
        let scales = [
            (BigInt::from(1), BigInt::from(1)),
            (BigInt::from(254), BigInt::from(10_000)),
            (pi.pow(18), BigInt::from(10).pow(1152)),
            (largest.clone(), BigInt::from(1)),
            (BigInt::from(1), largest.clone()),
            (largest.clone(), &largest - 2),
        ];
        for value in values() {
            for (numerator, denominator) in &scales {
                for (target_numerator, target_denominator) in &scales {
                    let (scale, big_scale) = wide(numerator, denominator);
                    let (target, big_target) = wide(target_numerator, target_denominator);
                    let exact = big(value) * big_scale / big_target;
                    // A product of zero keeps the sign of the value.
                    let expected = if exact.is_zero() { value } else { exact.to_f64().unwrap() };
                    let converted = Rational::from_f64(value).mul(&scale).div(&target).into_f64();
                    if expected.is_infinite() {
                        assert_eq!(converted, None, "{value:e}");
                    } else {
                        let converted = converted.unwrap();
                        assert_eq!(converted.to_bits(), expected.to_bits(), "{value:e}");
                    }
                }
            }
        }
    }

    #[test]
    fn sums_round_once_and_cancel_to_positive_zero() {
        let offsets = [
            Rational::from_fraction(27_315, 100),
            Rational::from_fraction(45_967, 180),
            Rational::from_f64(-1e300),
            Rational::from_f64(5e-324),
        ];
        for value in values() {
            for offset in &offsets {
                let expected = (big(value) + exact(offset)).to_f64().unwrap();
                let sum = Rational::from_f64(value).add(offset).into_f64();
                if expected.is_infinite() {
                    assert_eq!(sum, None, "{value:e}");
                } else {
                    assert_eq!(sum.unwrap().to_bits(), expected.to_bits(), "{value:e}");
                }
                let restored = Rational::from_f64(value).sub(offset).add(offset);
                assert_eq!(restored.into_f64().unwrap().to_bits(), (value + 0.0).to_bits());
            }
        }
        let canceled = Rational::from_fraction(1, 3).sub(&Rational::from_fraction(1, 3));
        assert!(canceled.is_zero());
        assert_eq!(canceled.into_f64().unwrap().to_bits(), 0);
        assert_eq!(Rational::from_f64(-0.0).into_f64().unwrap().to_bits(), (-0.0_f64).to_bits());
    }
}
