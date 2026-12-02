use std::{collections::HashMap, env, fs};

fn main() {
    let path = env::args().nth(1).unwrap_or("../inputs/day01.txt".into());
    let input = fs::read_to_string(&path).expect("input file not found");

    let pairs = sorted_counts(&input);
    println!("part 1: {}", part1(&pairs));
    println!("part 2: {}", part2(&pairs));
}

fn sorted_counts(input: &str) -> Vec<(u64, u64)> {
    let mut map: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let k = line.parse::<u64>().unwrap();
        *map.entry(k).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, u64)> = map.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs
}

fn part1(input: &[(u64, u64)]) -> u64 {
    input.iter().take(3).map(|pair| pair.0).product()
}

fn part2(input: &[(u64, u64)]) -> u64 {
    input.iter().rev().take(3).map(|pair| pair.0).product()
}
