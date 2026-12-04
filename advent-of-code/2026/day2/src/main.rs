use std::io::{self, Read};

use itertools::Itertools;

fn traverse(waypoints: &str) -> usize {
    let mut result = 0;

    // yes this is the ugly lazy solution, it's 7am and I couldn't immediately
    // do the very basic maths to do it cleverly
    for instr in waypoints.chars() {
        loop {
            result += 1;
            if ['r', 'o', 'y', 'g', 'b', 'v'][result % 6] == instr {
                break;
            }
        }
    }

    result
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    // Input from AoC includes a newline :(
    input = input
        .chars()
        .filter(|char| ['r', 'o', 'y', 'g', 'b', 'v'].contains(char))
        .collect();

    let part1_answer = traverse(&input);
    println!("{part1_answer}");

    let optimal_input = input
        .chars()
        .sorted_by_key(|instr| match instr {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => unreachable!(),
        })
        .collect::<String>();

    let part2_answer = traverse(&optimal_input);
    println!("{part2_answer}");
}
