use std::collections::HashMap;

use super::Solution;

pub struct Day;

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());
        println!("Part1: {}", part1(input));
        println!("Part2: {}", part2(input));
    }
}

fn part1(input: &[String]) -> u64 {
    let mut freq: HashMap<u64, usize> = HashMap::new();
    for line in input {
        if let Ok(num) = line.trim().parse::<u64>() {
            *freq.entry(num).or_insert(0) += 1;
        }
    }

    let mut pairs: Vec<(u64, usize)> = freq.into_iter().collect();
    pairs.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    let mut res: u64 = 1;
    for (key, _cnt) in pairs.iter().take(3) {
        res *= key;
    }

    res
}

fn part2(input: &[String]) -> u64 {
    let mut freq: HashMap<u64, usize> = HashMap::new();
    for line in input {
        if let Ok(num) = line.trim().parse::<u64>() {
            *freq.entry(num).or_insert(0) += 1;
        }
    }

    let mut pairs: Vec<(u64, usize)> = freq.into_iter().collect();
    pairs.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    let mut res: u64 = 1;
    for (key, _cnt) in pairs.iter().take(3) {
        res *= key;
    }

    res
}
