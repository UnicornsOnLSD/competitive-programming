use std::{collections::HashSet, io};

use itertools::Itertools;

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

    let part1_answer = trees
        .iter()
        .flat_map(|top_left| {
            let (top_left_y, top_left_x) = top_left;

            let bottom_lefts = trees.iter().filter(move |(candidate_y, candidate_x)| {
                candidate_y > top_left_y && candidate_x == top_left_x
            });

            let top_rights = trees.iter().filter(move |(candidate_y, candidate_x)| {
                candidate_y == top_left_y && candidate_x > top_left_x
            });

            bottom_lefts
                .cartesian_product(top_rights)
                .filter_map(|(bottom_left, top_right)| {
                    let (bottom_left_y, _) = bottom_left;
                    let (_, top_right_x) = top_right;

                    let bottom_right = (*bottom_left_y, *top_right_x);

                    if trees.contains(&bottom_right) {
                        Some((*top_left, *top_right, *bottom_left, bottom_right))
                    } else {
                        None
                    }
                })
        })
        .unique()
        .for_each(|rect| println!("{rect:?}"));
    // .count();

    // println!("{part1_answer}");
}
