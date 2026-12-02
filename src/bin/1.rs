//! Day 1: Dusty Shed

use std::{cmp::Reverse, collections::HashMap};

fn main() {
    const _SAMPLE_1_SOLUTION: u32 = 186_276;
    const TOP_N: usize = 3;

    let input = advent_of_code_2026::read_clipboard();
    eprintln!("Clipboard input:\n{input}");

    let values = input.lines().map(str::parse::<u32>);
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for value in values {
        let entry = counts.entry(value.unwrap_or_default()).or_default();
        *entry = entry.saturating_add(1);
    }
    let mut top_n = counts.into_iter().collect::<Vec<_>>();
    top_n.sort_by_key(|entry| Reverse(entry.1));
    let top_n = top_n
        .get(0..TOP_N)
        .unwrap()
        .iter()
        .map(|entry| entry.0)
        .product::<u32>();
    // assert!(_SAMPLE_1_SOLUTION == top_n);
    println!("Part 1 Solution: {top_n}");
}
