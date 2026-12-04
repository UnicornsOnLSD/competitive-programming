use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut part1_answer = 0;

    // yes this is the ugly lazy solution, it's 7am and I couldn't immediately
    // do the very basic maths to do it cleverly
    for instr in input.chars() {
        if instr == '\n' {
            continue;
        }

        loop {
            part1_answer += 1;
            if waypoints[part1_answer % waypoints.len()] == instr {
                break;
            }
        }
    }

    println!("{part1_answer}");
}
