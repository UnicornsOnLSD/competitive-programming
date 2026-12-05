use std::{collections::HashSet, io};

fn main() {
    let input = io::stdin()
        .lines()
        .map(Result::unwrap)
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<char>>>();

    let trees = input
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, cell)| **cell == '#')
                .map(move |(x, _)| (y, x))
        })
        .collect::<HashSet<_>>();

    let part1_answer: usize = trees
        .iter()
        .map(|(top_left_y, top_left_x)| {
            let bottom_lefts = trees.iter().filter(|(candidate_y, candidate_x)| {
                *candidate_y > *top_left_y && *candidate_x == *top_left_x
            });

            let top_rights = bottom_lefts.filter_map(|(bottom_left_y, _)| {
                let len = *bottom_left_y - *top_left_y;
                trees.get(&(*top_left_y, *top_left_x + len))
            });

            let bottom_rights = top_rights.filter_map(|(top_right_y, top_right_x)| {
                let len = *top_right_x - *top_left_x;
                trees.get(&(*top_right_y + len, *top_right_x))
            });

            bottom_rights.count()
        })
        .sum();

    println!("{part1_answer}");
}
