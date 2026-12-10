//! Natural numbers below 2^(64 · `LIMBS`), each holding its limbs up to the
//! highest nonzero one. Factors hold theirs below 2^4096, and conversions
//! multiply them in wider ones.

mod limbs;

use alloc::vec::Vec;
use core::{cmp::Ordering, fmt, iter::repeat, mem::swap};

use limbs::Limbs;

/// The number of 64-bit limbs of the numerator and the denominator of a factor.
pub(crate) const FACTOR_LIMBS: usize = 64;

/// A natural number below 2^(64 · `LIMBS`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Natural<const LIMBS: usize = FACTOR_LIMBS> {
    /// Little-endian limbs up to the highest nonzero one, at most `LIMBS`.
    limbs: Limbs,
}

impl<const LIMBS: usize> Natural<LIMBS> {
    /// Zero.
    pub(crate) const ZERO: Self = Self { limbs: Limbs::EMPTY };

    /// The natural number of one limb.
    pub(crate) fn from_u64(value: u64) -> Self {
        Self { limbs: if value == 0 { Limbs::EMPTY } else { Limbs::from_slice(&[value]) } }
    }

    /// The natural number of little-endian limbs, if it fits.
    pub(crate) fn from_limbs(limbs: &[u64]) -> Option<Self> {
        let length =
            limbs.iter().rposition(|limb| *limb != 0).map_or(0, |top| top.saturating_add(1));
        let limbs = limbs.get(..length).filter(|_| length <= LIMBS)?;
        Some(Self { limbs: Limbs::from_slice(limbs) })
    }

    /// The natural number written in decimal digits, if it fits.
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

    /// The same number with `WIDER` limbs.
    pub(crate) fn widen<const WIDER: usize>(&self) -> Natural<WIDER> {
        const { assert!(WIDER >= LIMBS, "a wider natural holds every narrower one") };
        Natural { limbs: self.limbs.clone() }
    }

    /// The number of bits up to the highest one.
    pub(crate) fn bits(&self) -> u32 {
        let Some(top) = self.limbs.last() else { return 0 };
        let lower = u32::try_from(self.limbs.len().saturating_sub(1)).unwrap_or(u32::MAX);
        lower
            .saturating_mul(u64::BITS)
            .saturating_add(u64::BITS.saturating_sub(top.leading_zeros()))
    }

    /// The limbs up to the highest nonzero one.
    pub(crate) fn limbs(&self) -> &[u64] {
        &self.limbs
    }

    /// Whether the number is zero.
    pub(crate) fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    /// Whether the number is one.
    pub(crate) fn is_one(&self) -> bool {
        *self.limbs == [1]
    }

    /// Drops the zero limbs above the highest nonzero one.
    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    /// Divides by a nonzero `divisor` and returns the remainder.
    fn divide_limb(&mut self, divisor: u64) -> u64 {
        let mut remainder: u64 = 0;
        for limb in self.limbs.iter_mut().rev() {
            let dividend = (u128::from(remainder) << u64::BITS) | u128::from(*limb);
            let divisor = u128::from(divisor);
            let quotient =
                dividend.checked_div(divisor).and_then(|value| u64::try_from(value).ok());
            let rest = dividend.checked_rem(divisor).and_then(|value| u64::try_from(value).ok());
            *limb = quotient.unwrap_or_default();
            remainder = rest.unwrap_or_default();
        }
        self.trim();
        remainder
    }

    /// Multiplies by a nonzero `multiplier` and adds `addend`, unless the
    /// result does not fit.
    fn multiply_add(&mut self, multiplier: u64, addend: u64) -> Option<()> {
        let mut carry = addend;
        for limb in self.limbs.iter_mut() {
            (*limb, carry) = multiply_limbs(*limb, multiplier, 0, carry);
        }
        if carry != 0 {
            if self.limbs.len() >= LIMBS {
                return None;
            }
            self.limbs.push(carry);
        }
        Some(())
    }

    /// The product modulo 2^(64 · `LIMBS`), and whether it reaches that.
    fn overflowing_mul(&self, other: &Self) -> (Self, bool) {
        let length = self.limbs.len().saturating_add(other.limbs.len()).min(LIMBS);
        let mut product = Self { limbs: Limbs::zeroed(length) };
        let mut overflow = false;
        for (offset, left) in self.limbs.iter().enumerate().filter(|(_, left)| **left != 0) {
            let mut slots = product.limbs.iter_mut().skip(offset);
            let mut carry = 0;
            for right in other.limbs.iter() {
                let Some(slot) = slots.next() else {
                    overflow = true;
                    break;
                };
                (*slot, carry) = multiply_limbs(*left, *right, *slot, carry);
            }
            if carry != 0 {
                match slots.next() {
                    Some(slot) => *slot = carry,
                    None => overflow = true,
                }
            }
        }
        product.trim();
        (product, overflow)
    }

    /// The product, unless it does not fit.
    pub(crate) fn checked_mul(&self, other: &Self) -> Option<Self> {
        let (product, overflow) = self.overflowing_mul(other);
        (!overflow).then_some(product)
    }

    /// The product, dropping what reaches 2^(64 · `LIMBS`).
    pub(crate) fn wrapping_mul(&self, other: &Self) -> Self {
        self.overflowing_mul(other).0
    }

    /// Adds a number, dropping what reaches 2^(64 · `LIMBS`).
    pub(crate) fn add(&mut self, other: &Self) {
        let length = self.limbs.len().max(other.limbs.len()).saturating_add(1).min(LIMBS);
        self.limbs.resize(length);
        let mut carry = false;
        for (limb, right) in self.limbs.iter_mut().zip(other.limbs.iter().chain(repeat(&0))) {
            (*limb, carry) = add_limbs(*limb, *right, carry);
        }
        self.trim();
    }

    /// The power, unless it does not fit.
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
        for limb in self.limbs.iter() {
            if *limb != 0 {
                return zeros.saturating_add(limb.trailing_zeros());
            }
            zeros = zeros.saturating_add(u64::BITS);
        }
        zeros
    }

    /// Divides by 2^`bits`, dropping the remainder.
    pub(crate) fn shift_right(&mut self, bits: u32) {
        let limbs = usize::try_from(bits / u64::BITS)
            .map_or(self.limbs.len(), |limbs| limbs.min(self.limbs.len()));
        self.limbs.remove_low(limbs);
        let bits = bits % u64::BITS;
        let mut high = 0;
        for limb in self.limbs.iter_mut().rev() {
            let low = *limb;
            let pair = (u128::from(high) << u64::BITS) | u128::from(low);
            // Bits `bits` to `bits + 63` of the pair, the higher ones shifted
            // out of the u128.
            *limb = ((pair << u64::BITS.wrapping_sub(bits)) >> u64::BITS) as u64;
            high = low;
        }
        self.trim();
    }

    /// Multiplies by 2^`bits`, dropping what reaches 2^(64 · `LIMBS`).
    pub(crate) fn shift_left(&mut self, bits: u32) {
        let limbs = usize::try_from(bits / u64::BITS).unwrap_or(LIMBS);
        if self.is_zero() || limbs >= LIMBS {
            self.limbs.truncate(0);
            return;
        }
        let bits = bits % u64::BITS;
        self.limbs.push(0);
        let mut low = 0;
        for limb in self.limbs.iter_mut() {
            let high = *limb;
            let pair = (u128::from(high) << u64::BITS) | u128::from(low);
            // Bits `64 - bits` to `127 - bits` of the pair, the higher ones
            // shifted out of the u128.
            *limb = ((pair << bits) >> u64::BITS) as u64;
            low = high;
        }
        self.limbs.resize(self.limbs.len().saturating_add(limbs));
        self.limbs.rotate_right(limbs);
        self.limbs.truncate(LIMBS);
        self.trim();
    }

    /// Subtracts a number no larger than this one.
    pub(crate) fn subtract(&mut self, other: &Self) {
        let mut borrow = false;
        for (limb, right) in self.limbs.iter_mut().zip(other.limbs.iter().chain(repeat(&0))) {
            (*limb, borrow) = subtract_limbs(*limb, *right, borrow);
        }
        self.trim();
    }

    /// The remainder by a nonzero `divisor`.
    fn remainder_limb(&self, divisor: u64) -> u64 {
        self.limbs.iter().rev().fold(0, |remainder, limb| {
            let dividend = (u128::from(remainder) << u64::BITS) | u128::from(*limb);
            dividend
                .checked_rem(u128::from(divisor))
                .and_then(|rest| u64::try_from(rest).ok())
                .unwrap_or_default()
        })
    }

    /// The greatest common divisor. With a one-limb operand it is that of the
    /// limb and the remainder of the other by it, and otherwise it comes from
    /// the binary algorithm.
    pub(crate) fn gcd(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        match (self.limbs(), other.limbs()) {
            ([limb], _) => return Self::from_u64(gcd_limb(*limb, other.remainder_limb(*limb))),
            (_, [limb]) => return Self::from_u64(gcd_limb(*limb, self.remainder_limb(*limb))),
            _ => {}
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
        let Some(first_divisor) = odd_divisor.limbs.first().copied() else { return Self::ZERO };
        let inverse = inverse(first_divisor);
        let remainder_length = remainder.limbs.len();
        let length = remainder_length
            .saturating_sub(odd_divisor.limbs.len())
            .saturating_add(1)
            .min(remainder_length);
        let mut quotient = Self { limbs: Limbs::zeroed(length) };
        for (offset, digit) in quotient.limbs.iter_mut().enumerate() {
            let mut slots = remainder.limbs.iter_mut().skip(offset);
            let Some(first) = slots.next() else { break };
            *digit = first.wrapping_mul(inverse);
            *first = 0;
            let (_, mut carry) = multiply_limbs(first_divisor, *digit, 0, 0);
            let mut borrow = false;
            for (slot, divisor_limb) in
                slots.zip(odd_divisor.limbs.iter().skip(1).chain(repeat(&0)))
            {
                let (low, high) = multiply_limbs(*divisor_limb, *digit, 0, carry);
                (*slot, borrow) = subtract_limbs(*slot, low, borrow);
                carry = high;
            }
        }
        quotient.trim();
        quotient
    }

    /// The square root, if the number is a square. The bits of the root are set
    /// from the highest down, each kept while its square stays at most the
    /// number.
    pub(crate) fn square_root(&self) -> Option<Self> {
        let mut root = Self::ZERO;
        for bit in (0..self.bits().div_ceil(2)).rev() {
            root.flip_bit(bit);
            if root.checked_mul(&root).is_none_or(|square| square > *self) {
                root.flip_bit(bit);
            }
        }
        root.checked_mul(&root).is_some_and(|square| square == *self).then_some(root)
    }

    /// Flips one bit, which lies below 2^(64 · `LIMBS`).
    fn flip_bit(&mut self, bit: u32) {
        let limb = usize::try_from(bit / u64::BITS).unwrap_or(usize::MAX);
        if self.limbs.len() <= limb {
            self.limbs.resize(limb.saturating_add(1));
        }
        if let Some(slot) = self.limbs.get_mut(limb) {
            *slot ^= 1 << (bit % u64::BITS);
        }
        self.trim();
    }
}

impl<const LIMBS: usize> Ord for Natural<LIMBS> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.limbs
            .len()
            .cmp(&other.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
    }
}

impl<const LIMBS: usize> PartialOrd for Natural<LIMBS> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const LIMBS: usize> fmt::Display for Natural<LIMBS> {
    /// Writes the decimal digits.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// 10^19, the largest power of ten below 2^64.
        const CHUNK: u64 = 10_000_000_000_000_000_000;
        let mut rest = self.clone();
        let mut chunks = Vec::new();
        while !rest.is_zero() {
            chunks.push(rest.divide_limb(CHUNK));
        }
        let mut chunks = chunks.iter().rev();
        write!(formatter, "{}", chunks.next().unwrap_or(&0))?;
        chunks.try_for_each(|chunk| write!(formatter, "{chunk:019}"))
    }
}

/// `left · right + addend + carry` as the low and the high limb. The sum
/// stays below 2^128.
fn multiply_limbs(left: u64, right: u64, addend: u64, carry: u64) -> (u64, u64) {
    let wide = u128::from(left)
        .wrapping_mul(u128::from(right))
        .wrapping_add(u128::from(addend))
        .wrapping_add(u128::from(carry));
    (((wide << u64::BITS) >> u64::BITS) as u64, (wide >> u64::BITS) as u64)
}

/// `left + right + carry` modulo 2^64, and whether it reaches 2^64.
fn add_limbs(left: u64, right: u64, carry: bool) -> (u64, bool) {
    let (sum, first) = left.overflowing_add(right);
    let (sum, second) = sum.overflowing_add(u64::from(carry));
    (sum, first || second)
}

/// `left - right - borrow` modulo 2^64, and whether it falls below zero.
fn subtract_limbs(left: u64, right: u64, borrow: bool) -> (u64, bool) {
    let (difference, first) = left.overflowing_sub(right);
    let (difference, second) = difference.overflowing_sub(u64::from(borrow));
    (difference, first || second)
}

/// The greatest common divisor, by the binary algorithm.
pub(crate) fn gcd_limb(left: u64, right: u64) -> u64 {
    if left == 0 || right == 0 {
        return left | right;
    }
    let common = (left | right).trailing_zeros();
    odd_gcd(left >> left.trailing_zeros(), right >> right.trailing_zeros()) << common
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

    use super::FACTOR_LIMBS as LIMBS;

    type Natural = super::Natural<LIMBS>;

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
    fn decimals_are_written_like_big_integers() {
        let powers = [0_u32, 19, 38].map(|power| BigUint::from(10_u8).pow(power));
        let samples = samples().into_iter().chain(powers).chain([BigUint::zero()]);
        for sample in samples {
            assert_eq!(natural(&sample).to_string(), sample.to_string());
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
        let avogadro = BigUint::from(602_214_076_u64) * BigUint::from(10_u8).pow(15);
        let divisors = [1, 2, 3, 7, 1000, 10_u64.pow(18), 1 << 63, u64::MAX];
        for large in samples.iter().chain([&avogadro, &(&avogadro * &avogadro)]) {
            for divisor in divisors {
                let expected = large.gcd(&BigUint::from(divisor));
                let small = Natural::from_u64(divisor);
                assert_eq!(big(&natural(large).gcd(&small)), expected, "{large} {divisor}");
                assert_eq!(big(&small.gcd(&natural(large))), expected, "{divisor} {large}");
            }
        }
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

    #[test]
    fn square_roots_are_exact_or_none() {
        let primes = BigUint::from(2_u8).pow(607) - 1_u8;
        let product = &primes * (BigUint::from(2_u8).pow(521) - 1_u8) * 3_u8;
        let roots = [
            BigUint::zero(),
            BigUint::one(),
            BigUint::one() << 2047,
            product,
            limit().sqrt() - 1_u8,
        ];
        for root in
            roots.into_iter().chain(samples().into_iter().filter(|sample| sample.bits() <= 2048))
        {
            let square = &root * &root;
            assert_eq!(
                natural(&square).square_root().as_ref().map(big),
                Some(root.clone()),
                "{root}"
            );
            if !root.is_zero() {
                assert_eq!(natural(&(&square + 1_u8)).square_root(), None, "{root}");
                assert_eq!(
                    natural(&(&square - 1_u8)).square_root().is_some(),
                    root.is_one(),
                    "{root}"
                );
            }
        }
        assert_eq!(natural(&(limit() - 1_u8)).square_root(), None);
    }
}
