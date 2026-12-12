use std::io;

fn shortest(barcode: &[char]) -> usize {
    'outer: for program_size in 1..=barcode.len() {
        let mut slots = vec!['?'; program_size];

        for (i, &c) in barcode.iter().enumerate() {
            if c == '?' {
                continue;
            }

            let j = i % program_size;

            if slots[j] == '?' {
                slots[j] = c;
            } else if slots[j] != c {
                continue 'outer;
            }
        }

        return program_size;
    }

    unreachable!()
}

fn main() {
    let input = io::stdin()
        .lines()
        .map(Result::unwrap)
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let part1_answer = input.iter().map(|barcode| shortest(barcode)).sum::<usize>();

    println!("{part1_answer}");

    let part2_answer = shortest(&input.concat());

    println!("{part2_answer}");
}
