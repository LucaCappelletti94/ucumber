//! The hash of the perfect hash table over the simple units, which the table
//! generator builds and the lookup reads.

/// FNV-1a over the bytes, mixed.
pub(crate) fn hash(bytes: &[u8]) -> u64 {
    mix(bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    }))
}

/// The bucket of a hash among `buckets`.
pub(crate) fn bucket(hash: u64, buckets: usize) -> usize {
    reduce(hash, buckets)
}

/// The slot of a hash among `slots`, under the displacement of its bucket.
pub(crate) fn slot(hash: u64, displacement: u16, slots: usize) -> usize {
    reduce(mix(hash ^ u64::from(displacement)), slots)
}

/// The finalizer of `SplitMix64`, which makes every bit depend on every other.
fn mix(value: u64) -> u64 {
    let value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

/// The hash scaled to an index below `length`.
fn reduce(hash: u64, length: usize) -> usize {
    let length = u64::try_from(length).unwrap_or(u64::MAX);
    usize::try_from(u128::from(hash).wrapping_mul(u128::from(length)) >> u64::BITS)
        .unwrap_or(usize::MAX)
}
