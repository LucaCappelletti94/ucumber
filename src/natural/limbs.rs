//! Little-endian limbs, in place up to `INLINE` of them and on the heap above.

use alloc::{vec, vec::Vec};
use core::{
    fmt,
    hash::{Hash, Hasher},
    ops::{Deref, DerefMut},
};

/// The most limbs held in place, enough for the terms of a conversion between
/// units whose factors fit a limb.
const INLINE: usize = 4;

/// Little-endian limbs.
#[derive(Clone)]
pub(super) struct Limbs(Storage);

/// Where the limbs live.
#[derive(Clone)]
enum Storage {
    /// The first `length` of `limbs`.
    Inline { length: usize, limbs: [u64; INLINE] },
    /// Limbs that once outgrew the place.
    Heap(Vec<u64>),
}

impl Limbs {
    /// No limbs.
    pub(super) const EMPTY: Self = Self(Storage::Inline { length: 0, limbs: [0; INLINE] });

    /// A copy of the limbs of a slice.
    pub(super) fn from_slice(slice: &[u64]) -> Self {
        let mut limbs = [0; INLINE];
        match limbs.get_mut(..slice.len()) {
            Some(prefix) => {
                prefix.copy_from_slice(slice);
                Self(Storage::Inline { length: slice.len(), limbs })
            }
            None => Self(Storage::Heap(slice.to_vec())),
        }
    }

    /// `length` zero limbs.
    pub(super) fn zeroed(length: usize) -> Self {
        if length <= INLINE {
            Self(Storage::Inline { length, limbs: [0; INLINE] })
        } else {
            Self(Storage::Heap(vec![0; length]))
        }
    }

    /// Drops the limbs from `length` on, or appends zero limbs up to it.
    pub(super) fn resize(&mut self, length: usize) {
        match &mut self.0 {
            Storage::Inline { length: current, limbs } if length <= INLINE => {
                if let Some(appended) = limbs.get_mut(*current..length) {
                    appended.fill(0);
                }
                *current = length;
            }
            Storage::Inline { length: current, limbs } => {
                let mut heap = Vec::with_capacity(length.max(INLINE.saturating_mul(2)));
                heap.extend_from_slice(limbs.get(..*current).unwrap_or_default());
                heap.resize(length, 0);
                self.0 = Storage::Heap(heap);
            }
            Storage::Heap(heap) => heap.resize(length, 0),
        }
    }

    /// Appends a limb.
    pub(super) fn push(&mut self, limb: u64) {
        self.resize(self.len().saturating_add(1));
        if let Some(last) = self.last_mut() {
            *last = limb;
        }
    }

    /// Removes the highest limb.
    pub(super) fn pop(&mut self) -> Option<u64> {
        let last = self.last().copied()?;
        self.resize(self.len().saturating_sub(1));
        Some(last)
    }

    /// Drops the limbs from `length` on.
    pub(super) fn truncate(&mut self, length: usize) {
        if length < self.len() {
            self.resize(length);
        }
    }

    /// Drops the `count` lowest limbs, or all of them.
    pub(super) fn remove_low(&mut self, count: usize) {
        let count = count.min(self.len());
        self.copy_within(count.., 0);
        self.resize(self.len().saturating_sub(count));
    }
}

impl Deref for Limbs {
    type Target = [u64];

    fn deref(&self) -> &[u64] {
        match &self.0 {
            Storage::Inline { length, limbs } => limbs.get(..*length).unwrap_or_default(),
            Storage::Heap(heap) => heap,
        }
    }
}

impl DerefMut for Limbs {
    fn deref_mut(&mut self) -> &mut [u64] {
        match &mut self.0 {
            Storage::Inline { length, limbs } => limbs.get_mut(..*length).unwrap_or_default(),
            Storage::Heap(heap) => heap,
        }
    }
}

impl PartialEq for Limbs {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl Eq for Limbs {}

impl Hash for Limbs {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}

impl fmt::Debug for Limbs {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, formatter)
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{BuildHasher, RandomState};

    use super::{INLINE, Limbs};

    #[test]
    fn limbs_follow_a_vector_across_the_inline_bound() {
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let (mut limbs, mut model) = (Limbs::EMPTY, Vec::new());
        for _ in 0..20_000 {
            let value = next();
            let length = usize::try_from(next() % (3 * INLINE as u64)).unwrap();
            match next() % 6 {
                0 | 1 => {
                    limbs.push(value);
                    model.push(value);
                }
                2 => assert_eq!(limbs.pop(), model.pop()),
                3 => {
                    limbs.resize(length);
                    model.resize(length, 0);
                }
                4 => {
                    limbs.truncate(length);
                    model.truncate(length);
                }
                _ => {
                    let count = length % 3;
                    limbs.remove_low(count);
                    model.drain(..count.min(model.len()));
                }
            }
            if let Some(last) = limbs.last_mut() {
                *last ^= value;
                *model.last_mut().unwrap() ^= value;
            }
            assert_eq!(*limbs, *model);
            assert_eq!(limbs, Limbs::from_slice(&model));
            assert_eq!(*Limbs::zeroed(length), vec![0; length]);
        }
    }

    #[test]
    fn equal_limbs_compare_and_hash_equal_wherever_they_live() {
        let mut spilled = Limbs::from_slice(&[1, 2, 3, 4, 5, 6]);
        spilled.truncate(2);
        let mut grown = Limbs::from_slice(&[1]);
        grown.push(2);
        for limbs in [spilled, grown] {
            let inline = Limbs::from_slice(&[1, 2]);
            assert_eq!(limbs, inline);
            let hasher = RandomState::new();
            assert_eq!(hasher.hash_one(&limbs), hasher.hash_one(&inline));
        }
        assert_ne!(Limbs::from_slice(&[1, 2]), Limbs::from_slice(&[1, 2, 0]));
    }
}
