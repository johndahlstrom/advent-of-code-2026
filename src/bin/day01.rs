use std::collections::HashMap;
use std::fs;

fn main() {
    let text = fs::read_to_string("inputs/day01.txt").expect("could not read input file");

    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in text.lines() {
        let id = line.trim().parse().expect("line is not number");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();

    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    let most_common: u64 = pairs.iter().take(3).map(|(id, _)| id).product();

    println!("Part 1: {}", most_common);

    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    let least_common: u64 = pairs.iter().take(3).map(|(id, _)| id).product();

    println!("Part 2: {}", least_common);
}
