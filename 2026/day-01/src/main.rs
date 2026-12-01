use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let input = aoc_utils::puzzle_input()
        .lines()
        .map(|l| l.parse::<usize>().expect("invalid ID in puzzle input"));

    let mut ids = HashMap::<usize, usize>::new();
    for id in input {
        let count = ids.entry(id).or_default();
        *count += 1;
    }

    if ids.len() < 3 {
        panic!("too few IDs in puzzle input");
    }

    // Find top 3:
    let mut buckets = ids.into_iter().collect::<Vec<_>>();
    buckets.sort_unstable_by_key(|&(_id, count)| Reverse(count));

    let a = buckets[0].0;
    let b = buckets[1].0;
    let c = buckets[2].0;

    let p1_id_product = a * b * c;
    println!("Product of 3 most common IDs (part 1): {p1_id_product}");
}
