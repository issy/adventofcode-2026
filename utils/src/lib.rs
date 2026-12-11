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

pub fn permutations<T: Clone + Ord>(items: Vec<T>) -> Vec<Vec<T>> {
    let mut result = vec![];
    let mut current = items.clone();

    loop {
        result.push(current.clone());

        let index_a = match (0..current.len().saturating_sub(1))
            .rev()
            .find(|&i| current[i] < current[i + 1])
        {
            Some(i) => i,
            None => break,
        };
        let index_b = (index_a + 1..current.len())
            .rev()
            .find(|&index_b| current[index_b] > current[index_a])
            .unwrap();

        current.swap(index_a, index_b);
        current[index_a + 1..].reverse();
    }

    result
}
