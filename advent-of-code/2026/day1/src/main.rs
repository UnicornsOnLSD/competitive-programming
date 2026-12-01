use std::{collections::HashMap, io};

fn main() {
    let input = io::stdin()
        .lines()
        .map(Result::unwrap)
        .map(|line| line.parse::<u32>())
        .map(Result::unwrap)
        .collect::<Vec<_>>();

    let mut counts: HashMap<u32, u32> = HashMap::new();

    for id in input {
        *counts.entry(id).or_default() += 1;
    }

    let mut sorted_counts = counts.into_iter().collect::<Vec<_>>();
    sorted_counts.sort_by_key(|(_, count)| *count);

    let part1_answer = sorted_counts
        .iter()
        .rev()
        .take(3)
        .map(|(id, _)| *id)
        .reduce(|acc, e| acc * e)
        .unwrap();

    let part2_answer = sorted_counts
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .reduce(|acc, e| acc * e)
        .unwrap();

    println!("{part1_answer}");
    println!("{part2_answer}");
}
