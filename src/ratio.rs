//! Positive rational numbers in lowest terms, the factors of units.

use alloc::boxed::Box;
use core::{fmt, mem::swap};

use crate::{
    lookup::Factor,
    natural::{FACTOR_LIMBS, Natural, gcd_limb},
};

/// A positive rational number whose coprime numerator and denominator each lie
/// below 2^4096.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Ratio(Terms);

/// The numerator and the denominator, in machine words while both fit one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Terms {
    /// Both terms lie below 2^64.
    Small { numerator: u64, denominator: u64 },
    /// A term reaches 2^64. Few factors do, so they lie on the heap and leave
    /// units small.
    Large(Box<Large>),
}

/// Terms of which one reaches 2^64.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Large {
    numerator: Natural,
    denominator: Natural,
}

/// A term of a ratio, written in decimal digits.
pub(crate) enum Decimal<'ratio> {
    /// A term below 2^64.
    Small(u64),
    /// A term of a ratio with a term that reaches 2^64.
    Large(&'ratio Natural),
}

impl Decimal<'_> {
    /// Whether the term is one.
    pub(crate) fn is_one(&self) -> bool {
        match self {
            Self::Small(term) => *term == 1,
            Self::Large(term) => term.is_one(),
        }
    }
}

impl fmt::Display for Decimal<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Small(term) => write!(formatter, "{term}"),
            Self::Large(term) => write!(formatter, "{term}"),
        }
    }
}

impl Ratio {
    /// One.
    pub(crate) const fn one() -> Self {
        Self(Terms::Small { numerator: 1, denominator: 1 })
    }

    /// The ratio of coprime nonzero terms.
    fn new(numerator: Natural, denominator: Natural) -> Self {
        match (numerator.limbs(), denominator.limbs()) {
            (&[numerator], &[denominator]) => Self(Terms::Small { numerator, denominator }),
            _ => Self(Terms::Large(Box::new(Large { numerator, denominator }))),
        }
    }

    /// The ratio of coprime nonzero terms below 2^128.
    fn from_wide(numerator: u128, denominator: u128) -> Self {
        match (u64::try_from(numerator), u64::try_from(denominator)) {
            (Ok(numerator), Ok(denominator)) => Self(Terms::Small { numerator, denominator }),
            _ => Self::new(wide(numerator), wide(denominator)),
        }
    }

    /// The factor of the table, which the generator writes in lowest terms.
    pub(crate) fn from_factor(factor: &Factor) -> Option<Self> {
        if let (&[numerator], &[denominator]) = (factor.numerator, factor.denominator) {
            return (numerator != 0 && denominator != 0)
                .then_some(Self(Terms::Small { numerator, denominator }));
        }
        let numerator = Natural::from_limbs(factor.numerator)?;
        let denominator = Natural::from_limbs(factor.denominator)?;
        (!numerator.is_zero() && !denominator.is_zero()).then(|| Self::new(numerator, denominator))
    }

    /// A positive integer.
    pub(crate) fn from_integer(integer: Natural) -> Option<Self> {
        (!integer.is_zero()).then(|| Self::new(integer, Natural::from_u64(1)))
    }

    /// The reciprocal.
    pub(crate) fn reciprocal(self) -> Self {
        Self(match self.0 {
            Terms::Small { numerator, denominator } => {
                Terms::Small { numerator: denominator, denominator: numerator }
            }
            Terms::Large(mut large) => {
                let Large { numerator, denominator } = &mut *large;
                swap(numerator, denominator);
                Terms::Large(large)
            }
        })
    }

    /// The numerator, with `WIDER` limbs.
    pub(crate) fn numerator<const WIDER: usize>(&self) -> Natural<WIDER> {
        match &self.0 {
            Terms::Small { numerator, .. } => Natural::from_u64(*numerator),
            Terms::Large(large) => large.numerator.widen(),
        }
    }

    /// The denominator, with `WIDER` limbs.
    pub(crate) fn denominator<const WIDER: usize>(&self) -> Natural<WIDER> {
        match &self.0 {
            Terms::Small { denominator, .. } => Natural::from_u64(*denominator),
            Terms::Large(large) => large.denominator.widen(),
        }
    }

    /// The numerator and the denominator.
    pub(crate) fn terms(&self) -> (Decimal<'_>, Decimal<'_>) {
        match &self.0 {
            Terms::Small { numerator, denominator } => {
                (Decimal::Small(*numerator), Decimal::Small(*denominator))
            }
            Terms::Large(large) => {
                (Decimal::Large(&large.numerator), Decimal::Large(&large.denominator))
            }
        }
    }

    /// The product in lowest terms, unless a term reaches 2^4096.
    pub(crate) fn checked_mul(&self, other: &Self) -> Option<Self> {
        self.times(other, false)
    }

    /// The quotient in lowest terms, unless a term reaches 2^4096.
    pub(crate) fn checked_div(&self, other: &Self) -> Option<Self> {
        self.times(other, true)
    }

    /// The product with `other`, or with its reciprocal.
    fn times(&self, other: &Self, reciprocal: bool) -> Option<Self> {
        if let (
            Terms::Small { numerator, denominator },
            Terms::Small { numerator: other_numerator, denominator: other_denominator },
        ) = (&self.0, &other.0)
        {
            let (other_numerator, other_denominator) = if reciprocal {
                (*other_denominator, *other_numerator)
            } else {
                (*other_numerator, *other_denominator)
            };
            let left = gcd_limb(*numerator, other_denominator);
            let right = gcd_limb(other_numerator, *denominator);
            let product = |first: u64, first_divisor: u64, second: u64, second_divisor: u64| {
                u128::from(first.checked_div(first_divisor).unwrap_or(first))
                    .wrapping_mul(u128::from(second.checked_div(second_divisor).unwrap_or(second)))
            };
            return Some(Self::from_wide(
                product(*numerator, left, other_numerator, right),
                product(*denominator, right, other_denominator, left),
            ));
        }
        let (numerator, denominator): (Natural, Natural) = (self.numerator(), self.denominator());
        let (other_numerator, other_denominator): (Natural, Natural) = if reciprocal {
            (other.denominator(), other.numerator())
        } else {
            (other.numerator(), other.denominator())
        };
        let left = numerator.gcd(&other_denominator);
        let right = other_numerator.gcd(&denominator);
        let product_numerator =
            quotient(&numerator, &left).checked_mul(&quotient(&other_numerator, &right))?;
        let product_denominator =
            quotient(&denominator, &right).checked_mul(&quotient(&other_denominator, &left))?;
        Some(Self::new(product_numerator, product_denominator))
    }

    /// The terms of the quotient by `other` in lowest terms, when the terms of
    /// both ratios and of the quotient lie below 2^64.
    pub(crate) fn small_quotient(&self, other: &Self) -> Option<(u64, u64)> {
        let (
            Terms::Small { numerator, denominator },
            Terms::Small { numerator: other_numerator, denominator: other_denominator },
        ) = (&self.0, &other.0)
        else {
            return None;
        };
        let left = gcd_limb(*numerator, *other_numerator);
        let right = gcd_limb(*denominator, *other_denominator);
        let term = |first: u64, first_divisor: u64, second: u64, second_divisor: u64| {
            let product = u128::from(first.checked_div(first_divisor)?)
                .wrapping_mul(u128::from(second.checked_div(second_divisor)?));
            u64::try_from(product).ok()
        };
        Some((
            term(*numerator, left, *other_denominator, right)?,
            term(*denominator, right, *other_numerator, left)?,
        ))
    }

    /// The power, unless a term reaches 2^4096. Powers of coprime numbers stay
    /// coprime.
    pub(crate) fn checked_pow(&self, exponent: i8) -> Option<Self> {
        let magnitude = exponent.unsigned_abs();
        let small = match &self.0 {
            Terms::Small { numerator, denominator } => {
                numerator
                    .checked_pow(u32::from(magnitude))
                    .zip(denominator.checked_pow(u32::from(magnitude)))
            }
            Terms::Large(_) => None,
        };
        let power = match small {
            Some((numerator, denominator)) => Self(Terms::Small { numerator, denominator }),
            None => {
                Self::new(
                    self.numerator::<FACTOR_LIMBS>().checked_pow(magnitude)?,
                    self.denominator::<FACTOR_LIMBS>().checked_pow(magnitude)?,
                )
            }
        };
        Some(if exponent < 0 { power.reciprocal() } else { power })
    }

    /// The square root, if both terms are squares, which a ratio in lowest
    /// terms is exactly when it is a square.
    pub(crate) fn square_root(&self) -> Option<Self> {
        match &self.0 {
            Terms::Small { numerator, denominator } => {
                let root = |term: u64| {
                    let root = term.isqrt();
                    (root.checked_mul(root) == Some(term)).then_some(root)
                };
                Some(Self(Terms::Small {
                    numerator: root(*numerator)?,
                    denominator: root(*denominator)?,
                }))
            }
            Terms::Large(large) => {
                Some(Self::new(large.numerator.square_root()?, large.denominator.square_root()?))
            }
        }
    }
}

fn quotient(dividend: &Natural, divisor: &Natural) -> Natural {
    if divisor.is_one() { dividend.clone() } else { dividend.divide_exact(divisor) }
}

/// The natural number below 2^128.
fn wide(value: u128) -> Natural {
    let (high, low) = (value >> u64::BITS, value & u128::from(u64::MAX));
    let limbs = [low, high].map(|limb| u64::try_from(limb).unwrap_or_default());
    Natural::from_limbs(&limbs).unwrap_or(Natural::ZERO)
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
        Ratio::new(natural(big.numer()), natural(big.denom()))
    }

    fn to_big(ratio: &Ratio) -> Big<BigUint> {
        Big::new_raw(big(&ratio.numerator()), big(&ratio.denominator()))
    }

    #[test]
    fn products_and_quotients_stay_in_lowest_terms() {
        let values = [
            ratio(1, 1),
            ratio(2, 3),
            ratio(9, 4),
            ratio(127, 5000),
            ratio(1000, 1),
            ratio(1, 1000),
            ratio(u64::MAX, 6),
            Ratio::new(natural(&(BigUint::one() << 100)), Natural::from_u64(3)),
            Ratio::new(Natural::from_u64(10), natural(&(BigUint::from(3_u8).pow(50)))),
        ];
        for left in &values {
            for right in &values {
                let product = left.checked_mul(right).unwrap();
                assert_eq!(to_big(&product), to_big(left) * to_big(right));
                let quotient = left.checked_div(right).unwrap();
                assert_eq!(to_big(&quotient), to_big(left) / to_big(right));
                assert_eq!(Some(&quotient), left.checked_mul(&right.clone().reciprocal()).as_ref());
                assert_eq!(product.checked_div(right).as_ref(), Some(left));
            }
        }
        assert_eq!(ratio(2, 3).checked_mul(&ratio(3, 2)), Some(Ratio::one()));
        assert_eq!(ratio(2, 3).checked_div(&ratio(2, 3)), Some(Ratio::one()));
        let half = Ratio::new(natural(&(BigUint::one() << 2048)), Natural::from_u64(1));
        assert!(half.checked_div(&half.clone().reciprocal()).is_none());
    }

    #[test]
    fn small_quotients_are_in_lowest_terms_or_none() {
        let values = [ratio(1, 1), ratio(2, 3), ratio(9, 4), ratio(127, 5000), ratio(u64::MAX, 6)];
        for left in &values {
            for right in &values {
                let quotient = to_big(left) / to_big(right);
                let fits = |term: &BigUint| u64::try_from(term).is_ok();
                let expected = (fits(quotient.numer()) && fits(quotient.denom())).then(|| {
                    (
                        u64::try_from(quotient.numer()).unwrap(),
                        u64::try_from(quotient.denom()).unwrap(),
                    )
                });
                assert_eq!(left.small_quotient(right), expected, "{left:?} {right:?}");
            }
        }
        let large = Ratio::new(natural(&(BigUint::one() << 100)), Natural::from_u64(3));
        assert_eq!(large.small_quotient(&Ratio::one()), None);
        assert_eq!(Ratio::one().small_quotient(&large), None);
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
        let wide = Ratio::new(natural(&(BigUint::one() << 300)), Natural::from_u64(3));
        assert!(wide.checked_pow(13).is_some());
        assert!(wide.checked_pow(14).is_none());
        assert!(wide.checked_pow(-14).is_none());
        let half = Ratio::new(natural(&(BigUint::one() << 2048)), Natural::from_u64(1));
        assert!(half.checked_mul(&half).is_none());
        assert_eq!(half.checked_mul(&half.clone().reciprocal()), Some(Ratio::one()));
    }

    #[test]
    fn square_roots_need_both_terms_square() {
        let large = |base: u8, exponent: u32| natural(&BigUint::from(base).pow(exponent));
        for (square, root) in [
            (ratio(9, 4), Some(ratio(3, 2))),
            (ratio(1, 1), Some(Ratio::one())),
            (ratio(u64::from(u32::MAX).pow(2), 1), Some(ratio(u64::from(u32::MAX), 1))),
            (ratio(2, 1), None),
            (ratio(4, 3), None),
            (ratio(u64::MAX, 1), None),
            (
                Ratio::new(large(10, 40), large(7, 40)),
                Some(Ratio::new(large(10, 20), large(7, 20))),
            ),
            (Ratio::new(large(3, 80), large(2, 70)), Some(Ratio::new(large(3, 40), large(2, 35)))),
            (Ratio::new(large(3, 81), Natural::from_u64(1)), None),
        ] {
            assert_eq!(square.square_root(), root, "{square:?}");
        }
    }
}
