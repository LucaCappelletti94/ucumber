//! Positive rational numbers in lowest terms, the factors of units (M3).

use crate::{lookup::Factor, natural::Natural};

/// A positive rational number whose coprime numerator and denominator each lie
/// below 2^4096.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ratio {
    numerator: Natural,
    denominator: Natural,
}

impl Ratio {
    /// One.
    pub(crate) fn one() -> Self {
        Self { numerator: Natural::from_u64(1), denominator: Natural::from_u64(1) }
    }

    /// The factor of the table, which the generator writes in lowest terms.
    pub(crate) fn from_factor(factor: &Factor) -> Option<Self> {
        let numerator = Natural::from_limbs(factor.numerator)?;
        let denominator = Natural::from_limbs(factor.denominator)?;
        (!numerator.is_zero() && !denominator.is_zero()).then_some(Self { numerator, denominator })
    }

    /// A positive integer.
    pub(crate) fn from_integer(integer: Natural) -> Option<Self> {
        (!integer.is_zero()).then(|| Self { numerator: integer, denominator: Natural::from_u64(1) })
    }

    /// The reciprocal.
    pub(crate) fn reciprocal(self) -> Self {
        Self { numerator: self.denominator, denominator: self.numerator }
    }

    /// The numerator.
    pub(crate) fn numerator(&self) -> &Natural {
        &self.numerator
    }

    /// The denominator.
    pub(crate) fn denominator(&self) -> &Natural {
        &self.denominator
    }

    /// The product in lowest terms, unless a term reaches 2^4096.
    pub(crate) fn checked_mul(&self, other: &Self) -> Option<Self> {
        let left = self.numerator.gcd(&other.denominator);
        let right = other.numerator.gcd(&self.denominator);
        let numerator =
            quotient(&self.numerator, &left).checked_mul(&quotient(&other.numerator, &right))?;
        let denominator = quotient(&self.denominator, &right)
            .checked_mul(&quotient(&other.denominator, &left))?;
        Some(Self { numerator, denominator })
    }

    /// The power, unless a term reaches 2^4096. Powers of coprime numbers stay
    /// coprime.
    pub(crate) fn checked_pow(&self, exponent: i8) -> Option<Self> {
        let magnitude = exponent.unsigned_abs();
        let power = Self {
            numerator: self.numerator.checked_pow(magnitude)?,
            denominator: self.denominator.checked_pow(magnitude)?,
        };
        Some(if exponent < 0 { power.reciprocal() } else { power })
    }
}

fn quotient(dividend: &Natural, divisor: &Natural) -> Natural {
    if divisor.is_one() { dividend.clone() } else { dividend.divide_exact(divisor) }
}

#[cfg(test)]
mod tests {
    use num_bigint::BigUint;
    use num_rational::Ratio as Big;
    use num_traits::One;

    use super::Ratio;
    use crate::natural::Natural;

    fn natural(big: &BigUint) -> Natural {
        Natural::from_limbs(&big.to_u64_digits()).unwrap()
    }

    fn big(natural: &Natural) -> BigUint {
        natural.limbs().iter().rev().fold(BigUint::default(), |big, limb| (big << 64) + limb)
    }

    fn ratio(numerator: u64, denominator: u64) -> Ratio {
        let big = Big::new(BigUint::from(numerator), BigUint::from(denominator));
        Ratio { numerator: natural(big.numer()), denominator: natural(big.denom()) }
    }

    fn to_big(ratio: &Ratio) -> Big<BigUint> {
        Big::new_raw(big(&ratio.numerator), big(&ratio.denominator))
    }

    #[test]
    fn products_stay_in_lowest_terms() {
        let values = [
            ratio(1, 1),
            ratio(2, 3),
            ratio(9, 4),
            ratio(127, 5000),
            ratio(1000, 1),
            ratio(1, 1000),
            ratio(u64::MAX, 6),
        ];
        for left in &values {
            for right in &values {
                let product = left.checked_mul(right).unwrap();
                assert_eq!(to_big(&product), to_big(left) * to_big(right));
                let quotient = left.checked_mul(&right.clone().reciprocal()).unwrap();
                assert_eq!(to_big(&quotient), to_big(left) / to_big(right));
            }
        }
        assert_eq!(ratio(2, 3).checked_mul(&ratio(3, 2)), Some(Ratio::one()));
    }

    #[test]
    fn powers_cover_negative_and_zero_exponents() {
        assert_eq!(ratio(2, 3).checked_pow(3), Some(ratio(8, 27)));
        assert_eq!(ratio(2, 3).checked_pow(-2), Some(ratio(9, 4)));
        assert_eq!(ratio(2, 3).checked_pow(0), Some(Ratio::one()));
        let power = ratio(10, 7).checked_pow(127).unwrap();
        assert_eq!(
            to_big(&power),
            Big::new(BigUint::from(10_u8).pow(127), BigUint::from(7_u8).pow(127))
        );
    }

    #[test]
    fn a_term_reaching_two_to_the_4096_is_refused() {
        let wide = Ratio {
            numerator: natural(&(BigUint::one() << 300)),
            denominator: Natural::from_u64(3),
        };
        assert!(wide.checked_pow(13).is_some());
        assert!(wide.checked_pow(14).is_none());
        assert!(wide.checked_pow(-14).is_none());
        let half = Ratio {
            numerator: natural(&(BigUint::one() << 2048)),
            denominator: Natural::from_u64(1),
        };
        assert!(half.checked_mul(&half).is_none());
        assert_eq!(half.checked_mul(&half.clone().reciprocal()), Some(Ratio::one()));
    }
}
