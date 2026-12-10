//! The perfect hash over the simple units that `src/lookup.rs` reads, by hash
//! and displace. Each bucket of about four keys takes the smallest
//! displacement that sends all its keys to free slots, the largest buckets
//! first.

use std::cmp::Reverse;

use crate::hash::{bucket, hash, slot};

/// The keys per bucket.
const BUCKET_SIZE: usize = 4;

/// The displacement of every bucket and the key of every slot.
#[derive(Debug)]
pub struct PerfectHash {
    pub displacements: Vec<u16>,
    pub slots: Vec<Option<usize>>,
}

/// Places every key, unless a bucket finds no displacement, which only keys of
/// equal hash cause.
pub fn build(keys: &[&[u8]]) -> Option<PerfectHash> {
    let slot_count = keys.len().saturating_add(keys.len() / 8).saturating_add(1);
    let bucket_count = keys.len().div_ceil(BUCKET_SIZE).max(1);
    let mut buckets: Vec<Vec<(u64, usize)>> = vec![Vec::new(); bucket_count];
    for (key, bytes) in keys.iter().enumerate() {
        let hash = hash(bytes);
        buckets.get_mut(bucket(hash, bucket_count))?.push((hash, key));
    }
    let mut order: Vec<usize> = (0..bucket_count).collect();
    order.sort_by_key(|index| Reverse(buckets.get(*index).map_or(0, Vec::len)));
    let mut displacements = vec![0; bucket_count];
    let mut slots: Vec<Option<usize>> = vec![None; slot_count];
    for index in order {
        let members = buckets.get(index)?;
        let displacement = (0..=u16::MAX).find(|displacement| {
            let mut taken: Vec<usize> =
                members.iter().map(|(hash, _)| slot(*hash, *displacement, slot_count)).collect();
            taken.sort_unstable();
            taken.dedup();
            taken.len() == members.len()
                && taken.iter().all(|taken| slots.get(*taken).is_some_and(Option::is_none))
        })?;
        *displacements.get_mut(index)? = displacement;
        for (hash, key) in members {
            *slots.get_mut(slot(*hash, displacement, slot_count))? = Some(*key);
        }
    }
    Some(PerfectHash { displacements, slots })
}

#[cfg(test)]
mod tests {
    use super::{PerfectHash, build};
    use crate::hash::{bucket, hash, slot};

    fn find(table: &PerfectHash, key: &[u8]) -> Option<usize> {
        let hash = hash(key);
        let displacement = table.displacements[bucket(hash, table.displacements.len())];
        table.slots[slot(hash, displacement, table.slots.len())]
    }

    #[test]
    fn every_key_lands_in_its_own_slot() {
        let owned: Vec<String> = (0..3000).map(|index| format!("[u{index}]")).collect();
        let keys: Vec<&[u8]> = owned.iter().map(String::as_bytes).collect();
        let table = build(&keys).unwrap();
        for (index, key) in keys.iter().enumerate() {
            assert_eq!(find(&table, key), Some(index));
        }
        assert_eq!(table.slots.iter().flatten().count(), keys.len());
    }

    #[test]
    fn keys_of_equal_hash_find_no_table() {
        assert!(build(&[b"m", b"m"]).is_none());
        assert!(build(&[]).is_some_and(|table| table.slots.iter().all(Option::is_none)));
    }
}
