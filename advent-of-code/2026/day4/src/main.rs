use std::{collections::VecDeque, io};

fn validate(program: &[char], barcode: &[char]) -> bool {
    let mut i = 0;

    while i < barcode.len() {
        if program[i % program.len()] != barcode[i] && barcode[i] != '?' {
            return false;
        }
        i += 1;
    }

    true
}

fn shortest(barcode: &[char]) -> usize {
    let colours = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut queue = VecDeque::from([
        vec!['r'],
        vec!['o'],
        vec!['y'],
        vec!['g'],
        vec!['b'],
        vec!['v'],
    ]);

    while let Some(program) = queue.pop_front() {
        if validate(&program, barcode) {
            return program.len();
        }

        for colour in colours {
            let mut new_program = program.clone();
            new_program.push(colour);
            queue.push_back(new_program);
        }
    }

    unreachable!();
}

fn main() {
    let input = io::stdin()
        .lines()
        .map(Result::unwrap)
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let part1_answer = input.iter().map(|barcode| shortest(barcode)).sum::<usize>();

    println!("{part1_answer}");
}
