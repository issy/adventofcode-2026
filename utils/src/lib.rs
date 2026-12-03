use std::collections::HashMap;
use std::hash::Hash;

pub mod grid;
pub mod test;

pub fn count_frequency<T: Eq + Hash>(collection: Vec<T>) -> HashMap<T, u64> {
    collection
        .into_iter()
        .fold(HashMap::new(), |mut counts, key| {
            *counts.entry(key).or_insert(0) += 1;
            counts
        })
}
