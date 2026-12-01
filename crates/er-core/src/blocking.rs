use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use crate::NormalizedRecord;
use crate::phonetic::soundex;

pub(crate) fn candidate_pairs(
    records: &[NormalizedRecord],
    max_block_size: usize,
) -> Vec<(u32, u32)> {
    let mut keys: Vec<(u64, u32)> = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let index = index as u32;
        let mut push = |key: u64| keys.push((key, index));
        let firsts: Vec<String> = record
            .first_name_forms
            .iter()
            .map(|name| soundex(name))
            .collect();
        let last = record.last_name.as_deref().map(soundex);

        for date in &record.dob {
            for name in firsts.iter().chain(&last) {
                push(hash(&("name-dob", name, date)));
            }
        }
        if let Some(phone) = &record.phone {
            push(hash(&("phone", phone)));
        }
        if let Some(email) = &record.email {
            push(hash(&("email", email)));
        }
        if let Some(last) = &last {
            for first in &firsts {
                push(hash(&("names", first.min(last), first.max(last))));
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();

    let mut pairs = Vec::new();
    for block in keys.chunk_by(|a, b| a.0 == b.0) {
        if block.len() > max_block_size {
            continue;
        }
        for (position, &(_, a)) in block.iter().enumerate() {
            for &(_, b) in &block[position + 1..] {
                pairs.push((a.min(b), a.max(b)));
            }
        }
    }
    pairs.sort_unstable();
    pairs.dedup();

    pairs
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);

    hasher.finish()
}
