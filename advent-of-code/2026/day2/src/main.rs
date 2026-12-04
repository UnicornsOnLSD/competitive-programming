use std::io::{self, Read};

fn instr_index(instr: char) -> u8 {
    match instr {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let part1_answer = input.chars().fold(0, |acc, instr| {
        // Nearest "block" of roygbv
        let start_pattern = acc / 6;

        // How far away are we from that start pattern?
        let distance_from_start = acc % 6;

        let step = match instr {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 0,
        };

        let ans = start_pattern + step + distance_from_start;
        println!("{ans}");
        ans
    });

    println!("{part1_answer}");
}
