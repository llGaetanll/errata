use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use rayon::prelude::*;

use crate::NormalizedRecord;
use crate::phonetic::soundex;

pub(crate) fn candidate_pairs(
    records: &[NormalizedRecord],
    max_block_size: usize,
) -> Vec<(u32, u32)> {
    let mut keys: Vec<(u64, u32)> = records
        .par_iter()
        .enumerate()
        .flat_map_iter(|(index, record)| {
            keys(record).into_iter().map(move |key| (key, index as u32))
        })
        .collect();
    keys.par_sort_unstable();
    keys.dedup();

    let mut pairs: Vec<(u32, u32)> = keys
        .par_chunk_by(|a, b| a.0 == b.0)
        .filter(|block| block.len() <= max_block_size)
        .flat_map_iter(|block| {
            block
                .iter()
                .enumerate()
                .flat_map(move |(position, &(_, a))| {
                    block[position + 1..]
                        .iter()
                        .map(move |&(_, b)| (a.min(b), a.max(b)))
                })
        })
        .collect();
    pairs.par_sort_unstable();
    pairs.dedup();

    pairs
}

fn keys(record: &NormalizedRecord) -> Vec<u64> {
    let mut keys = Vec::new();
    let firsts: Vec<String> = record
        .first_name_forms
        .iter()
        .map(|name| soundex(name))
        .collect();
    let last = record.last_name.as_deref().map(soundex);

    for date in &record.dob {
        for name in firsts.iter().chain(&last) {
            keys.push(hash(&("name-dob", name, date)));
        }
    }
    if let Some(phone) = &record.phone {
        keys.push(hash(&("phone", phone)));
    }
    if let Some(email) = &record.email {
        keys.push(hash(&("email", email)));
    }
    if let Some(last) = &last {
        for first in &firsts {
            keys.push(hash(&("names", first.min(last), first.max(last))));
        }
    }

    keys
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);

    hasher.finish()
}
