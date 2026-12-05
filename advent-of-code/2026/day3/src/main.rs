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

    let part2_answer = trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|(a, b)| {
            if a == b {
                return false;
            }

            let (a_y, a_x) = a;
            let (b_y, b_x) = b;

            if b_y < a_y || b_x <= a_x {
                return false;
            }

            let vector_y = *a_y as isize - *b_y as isize;
            let vector_x = *a_x as isize - *b_x as isize;

            trees.contains(&(
                b_y.overflowing_add(vector_x as usize).0,
                b_x.overflowing_sub(vector_y as usize).0,
            )) && trees.contains(&(
                a_y.overflowing_add(vector_x as usize).0,
                a_x.overflowing_sub(vector_y as usize).0,
            ))
        })
        .count();

    println!("{part2_answer}");
}
