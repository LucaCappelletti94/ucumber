//! Natural numbers below 2^4096 held without allocation, the numerators and
//! denominators of factors (M3).

use core::{
    cmp::Ordering,
    iter::{once, repeat},
    mem::swap,
};

/// The number of 64-bit limbs of a natural number.
pub(crate) const LIMBS: usize = 64;

/// A natural number below 2^4096.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Natural {
    /// Little-endian limbs, zero from `length` on.
    limbs: [u64; LIMBS],
    /// The number of limbs up to the highest nonzero one.
    length: usize,
}

impl Natural {
    /// Zero.
    pub(crate) const ZERO: Self = Self { limbs: [0; LIMBS], length: 0 };

    /// The natural number of one limb.
    pub(crate) fn from_u64(value: u64) -> Self {
        let mut natural = Self::ZERO;
        if let Some(first) = natural.limbs.first_mut() {
            *first = value;
        }
        natural.normalize();
        natural
    }

    /// The natural number of little-endian limbs, if it is below 2^4096.
    pub(crate) fn from_limbs(limbs: &[u64]) -> Option<Self> {
        let mut natural = Self::ZERO;
        let mut source = limbs.iter();
        for (target, limb) in natural.limbs.iter_mut().zip(&mut source) {
            *target = *limb;
        }
        if source.any(|limb| *limb != 0) {
            return None;
        }
        natural.normalize();
        Some(natural)
    }

    /// The natural number written in decimal digits, if it is below 2^4096.
    pub(crate) fn from_decimal(digits: &str) -> Option<Self> {
        /// The most decimal digits a limb always holds.
        const CHUNK: usize = 19;
        let mut natural = Self::ZERO;
        for chunk in digits.as_bytes().chunks(CHUNK) {
            let mut value: u64 = 0;
            for byte in chunk {
                let digit = byte.checked_sub(b'0').filter(|digit| *digit <= 9)?;
                value = value.checked_mul(10)?.checked_add(u64::from(digit))?;
            }
            let multiplier = 10_u64.checked_pow(u32::try_from(chunk.len()).ok()?)?;
            natural.multiply_add(multiplier, value)?;
        }
        (!digits.is_empty()).then_some(natural)
    }

    /// The limbs up to the highest nonzero one.
    pub(crate) fn limbs(&self) -> &[u64] {
        self.limbs.get(..self.length).unwrap_or_default()
    }

    /// Whether the number is zero.
    pub(crate) fn is_zero(&self) -> bool {
        self.length == 0
    }

    /// Whether the number is one.
    pub(crate) fn is_one(&self) -> bool {
        self.limbs() == [1]
    }

    fn normalize(&mut self) {
        self.length = self.limbs.iter().rev().skip_while(|limb| **limb == 0).count();
    }

    /// Multiplies by `multiplier` and adds `addend`, unless the result
    /// reaches 2^4096.
    fn multiply_add(&mut self, multiplier: u64, addend: u64) -> Option<()> {
        let mut carry = addend;
        for limb in self.limbs.iter_mut().take(self.length) {
            (*limb, carry) = limb.carrying_mul(multiplier, carry);
        }
        if carry != 0 {
            *self.limbs.get_mut(self.length)? = carry;
        }
        self.normalize();
        Some(())
    }

    /// The product, unless it reaches 2^4096.
    pub(crate) fn checked_mul(&self, other: &Self) -> Option<Self> {
        let mut product = Self::ZERO;
        for (offset, left) in self.limbs().iter().enumerate() {
            let mut slots = product.limbs.iter_mut().skip(offset);
            let mut carry = 0;
            for right in other.limbs() {
                let slot = slots.next()?;
                (*slot, carry) = left.carrying_mul_add(*right, *slot, carry);
            }
            if carry != 0 {
                *slots.next()? = carry;
            }
        }
        product.normalize();
        Some(product)
    }

    /// The power, unless it reaches 2^4096.
    pub(crate) fn checked_pow(&self, exponent: u8) -> Option<Self> {
        let mut power = Self::from_u64(1);
        let mut square = self.clone();
        let mut remaining = exponent;
        loop {
            if remaining & 1 == 1 {
                power = power.checked_mul(&square)?;
            }
            remaining >>= 1;
            if remaining == 0 {
                return Some(power);
            }
            square = square.checked_mul(&square)?;
        }
    }

    fn trailing_zeros(&self) -> u32 {
        let mut zeros: u32 = 0;
        for limb in self.limbs() {
            if *limb != 0 {
                return zeros.saturating_add(limb.trailing_zeros());
            }
            zeros = zeros.saturating_add(u64::BITS);
        }
        zeros
    }

    /// Divides by 2^`bits`, dropping the remainder.
    fn shift_right(&mut self, bits: u32) {
        let limbs = usize::try_from(bits / u64::BITS).unwrap_or(LIMBS);
        let bits = bits % u64::BITS;
        let mut shifted = [0; LIMBS];
        let lower = self.limbs.iter().skip(limbs);
        let upper = self.limbs.iter().skip(limbs.saturating_add(1)).chain(repeat(&0));
        for (target, (low, high)) in shifted.iter_mut().zip(lower.zip(upper)) {
            let pair = (u128::from(*high) << u64::BITS) | u128::from(*low);
            // Bits `bits` to `bits + 63` of the pair, the higher ones shifted
            // out of the u128.
            *target = ((pair << u64::BITS.wrapping_sub(bits)) >> u64::BITS) as u64;
        }
        self.limbs = shifted;
        self.normalize();
    }

    /// Multiplies by 2^`bits`, dropping what reaches 2^4096.
    fn shift_left(&mut self, bits: u32) {
        let limbs = usize::try_from(bits / u64::BITS).unwrap_or(LIMBS);
        let bits = bits % u64::BITS;
        let mut shifted = [0; LIMBS];
        let lower = once(&0).chain(self.limbs.iter());
        for (target, (low, high)) in
            shifted.iter_mut().skip(limbs).zip(lower.zip(self.limbs.iter()))
        {
            let pair = (u128::from(*high) << u64::BITS) | u128::from(*low);
            // Bits `64 - bits` to `127 - bits` of the pair, the higher ones
            // shifted out of the u128.
            *target = ((pair << bits) >> u64::BITS) as u64;
        }
        self.limbs = shifted;
        self.normalize();
    }

    /// Subtracts a number no larger than this one.
    fn subtract(&mut self, other: &Self) {
        let mut borrow = false;
        let subtrahend = other.limbs().iter().chain(repeat(&0));
        for (limb, right) in self.limbs.iter_mut().take(self.length).zip(subtrahend) {
            (*limb, borrow) = limb.borrowing_sub(*right, borrow);
        }
        self.normalize();
    }

    /// The greatest common divisor, by the binary algorithm.
    pub(crate) fn gcd(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        let (mut odd, mut other_odd) = (self.clone(), other.clone());
        let (zeros, other_zeros) = (odd.trailing_zeros(), other_odd.trailing_zeros());
        odd.shift_right(zeros);
        other_odd.shift_right(other_zeros);
        loop {
            if let ([left], [right]) = (odd.limbs(), other_odd.limbs()) {
                odd = Self::from_u64(odd_gcd(*left, *right));
                break;
            }
            match odd.cmp(&other_odd) {
                Ordering::Equal => break,
                Ordering::Greater => swap(&mut odd, &mut other_odd),
                Ordering::Less => {}
            }
            other_odd.subtract(&odd);
            let zeros = other_odd.trailing_zeros();
            other_odd.shift_right(zeros);
        }
        odd.shift_left(zeros.min(other_zeros));
        odd
    }

    /// The quotient by a divisor of this number, by exact division modulo
    /// powers of 2^64 (Jebelean).
    pub(crate) fn divide_exact(&self, divisor: &Self) -> Self {
        let zeros = divisor.trailing_zeros();
        let (mut remainder, mut odd_divisor) = (self.clone(), divisor.clone());
        remainder.shift_right(zeros);
        odd_divisor.shift_right(zeros);
        let Some(first_divisor) = odd_divisor.limbs().first().copied() else { return Self::ZERO };
        let inverse = inverse(first_divisor);
        let length = remainder.length.saturating_sub(odd_divisor.length).saturating_add(1);
        let remainder_length = remainder.length;
        let mut quotient = Self::ZERO;
        for (offset, digit) in quotient.limbs.iter_mut().enumerate().take(length) {
            let mut slots = remainder.limbs.iter_mut().take(remainder_length).skip(offset);
            let Some(first) = slots.next() else { break };
            *digit = first.wrapping_mul(inverse);
            *first = 0;
            let (_, mut carry) = first_divisor.carrying_mul(*digit, 0);
            let mut borrow = false;
            for (slot, divisor_limb) in
                slots.zip(odd_divisor.limbs().iter().skip(1).chain(repeat(&0)))
            {
                let (low, high) = divisor_limb.carrying_mul(*digit, carry);
                (*slot, borrow) = slot.borrowing_sub(low, borrow);
                carry = high;
            }
        }
        quotient.normalize();
        quotient
    }
}

impl Ord for Natural {
    fn cmp(&self, other: &Self) -> Ordering {
        self.length
            .cmp(&other.length)
            .then_with(|| self.limbs().iter().rev().cmp(other.limbs().iter().rev()))
    }
}

impl PartialOrd for Natural {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The greatest common divisor of two odd numbers.
fn odd_gcd(mut left: u64, mut right: u64) -> u64 {
    while left != right {
        if left > right {
            swap(&mut left, &mut right);
        }
        right = right.wrapping_sub(left);
        right >>= right.trailing_zeros();
    }
    left
}

/// The inverse of an odd number modulo 2^64, by Newton's iteration, each step
/// doubling the correct low bits from the three of `odd · odd ≡ 1 (mod 8)`.
fn inverse(odd: u64) -> u64 {
    let mut inverse = odd;
    for _ in 0..5 {
        inverse = inverse.wrapping_mul(2_u64.wrapping_sub(odd.wrapping_mul(inverse)));
    }
    inverse
}

#[cfg(test)]
mod tests {
    use num_bigint::BigUint;
    use num_integer::Integer;
    use num_traits::{One, Zero};

    use super::{LIMBS, Natural};

    fn big(natural: &Natural) -> BigUint {
        natural.limbs().iter().rev().fold(BigUint::zero(), |big, limb| (big << 64) + limb)
    }

    fn natural(big: &BigUint) -> Natural {
        Natural::from_limbs(&big.to_u64_digits()).unwrap()
    }

    /// Deterministic numbers of every length from one limb to `LIMBS`, with
    /// runs of zero and all-one limbs.
    fn samples() -> Vec<BigUint> {
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut samples = vec![BigUint::one(), BigUint::from(2_u8), BigUint::from(u64::MAX)];
        for length in [1, 2, 3, 5, 8, 17, 31, 32, 33, 63, 64] {
            for shape in 0..3 {
                let limbs: Vec<u64> = (0..length)
                    .map(|index| {
                        match (shape, index % 3) {
                            (1, 0) => 0,
                            (2, _) => u64::MAX,
                            _ => next(),
                        }
                    })
                    .collect();
                let sample =
                    limbs.iter().rev().fold(BigUint::zero(), |big, limb| (big << 64) + limb);
                if !sample.is_zero() {
                    samples.push(sample);
                }
            }
        }
        samples
    }

    fn limit() -> BigUint {
        const BITS: usize = 64 * LIMBS;
        BigUint::one() << BITS
    }

    #[test]
    fn limbs_round_trip_and_bound_the_number() {
        for sample in samples() {
            assert_eq!(big(&natural(&sample)), sample);
        }
        assert_eq!(Natural::from_limbs(&[1, 0, 0]).unwrap().limbs(), [1]);
        assert_eq!(Natural::from_limbs(&[]).unwrap(), Natural::ZERO);
        assert!(Natural::from_limbs(&[0; LIMBS + 1]).is_some());
        let mut too_long = [0; LIMBS + 1];
        too_long[LIMBS] = 1;
        assert!(Natural::from_limbs(&too_long).is_none());
    }

    #[test]
    fn decimals_are_read_up_to_the_bound() {
        for text in [
            "1",
            "10",
            "18446744073709551615",
            "18446744073709551616",
            "1234567890123456789012345678901234567890",
        ] {
            assert_eq!(
                big(&Natural::from_decimal(text).unwrap()),
                text.parse::<BigUint>().unwrap()
            );
        }
        let largest = limit() - 1_u8;
        assert_eq!(big(&Natural::from_decimal(&largest.to_string()).unwrap()), largest);
        assert!(Natural::from_decimal(&limit().to_string()).is_none());
        assert!(Natural::from_decimal(&"9".repeat(1300)).is_none());
        for invalid in ["", "1a", "-1", " 1"] {
            assert!(Natural::from_decimal(invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn products_match_and_stop_at_the_bound() {
        let samples = samples();
        for left in &samples {
            for right in &samples {
                let expected = left * right;
                let product = natural(left).checked_mul(&natural(right));
                if expected < limit() {
                    assert_eq!(big(&product.unwrap()), expected);
                } else {
                    assert!(product.is_none());
                }
            }
        }
        let half = natural(&(BigUint::one() << 2048));
        assert!(half.checked_mul(&half).is_none());
        let below = natural(&(BigUint::one() << 2047));
        assert_eq!(big(&half.checked_mul(&below).unwrap()), BigUint::one() << 4095);
        assert_eq!(natural(&(limit() - 1_u8)).checked_mul(&Natural::from_u64(2)), None);
        assert_eq!(Natural::ZERO.checked_mul(&half), Some(Natural::ZERO));
    }

    #[test]
    fn greatest_common_divisors_match() {
        let samples = samples();
        for left in &samples {
            for right in &samples {
                let common = natural(left).gcd(&natural(right));
                assert_eq!(big(&common), left.gcd(right), "{left} {right}");
            }
        }
        let shared = BigUint::from(3_u8).pow(200) << 300;
        let left = &shared * BigUint::from(7_u8).pow(100);
        let right = &shared * BigUint::from(11_u8).pow(90) * 2_u8;
        assert_eq!(big(&natural(&left).gcd(&natural(&right))), shared);
        assert_eq!(Natural::ZERO.gcd(&Natural::from_u64(6)), Natural::from_u64(6));
    }

    #[test]
    fn exact_quotients_match() {
        let samples = samples();
        for left in &samples {
            for right in &samples {
                let product = left * right;
                if product >= limit() {
                    continue;
                }
                assert_eq!(
                    big(&natural(&product).divide_exact(&natural(right))),
                    *left,
                    "{left} {right}"
                );
            }
        }
        assert_eq!(Natural::ZERO.divide_exact(&Natural::from_u64(5)), Natural::ZERO);
    }

    #[test]
    fn order_follows_the_numbers() {
        let samples = samples();
        for left in &samples {
            for right in &samples {
                assert_eq!(natural(left).cmp(&natural(right)), left.cmp(right));
            }
        }
        assert!(Natural::from_u64(1).is_one());
        assert!(!Natural::from_limbs(&[1, 1]).unwrap().is_one());
    }
}
