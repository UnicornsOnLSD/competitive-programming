use std::{collections::{HashSet}, fmt::Debug, io};

use itertools::Itertools;
use lazy_regex::regex_switch;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

impl Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append(a) => write!(f, "[{a}]"),
            Self::Multiply(a) => write!(f, "[*{a}]"),
            Self::Divide(a) => write!(f, "[/{a}]"),
            Self::Replace { from, to } => write!(f, "[{from}->{to}]"),
            Self::Octal => f.write_str("[oct]"),
            Self::Backspace => f.write_str("[bksp]"),
        }
    }
}

fn parse_button(button: &str) -> Option<Button> {
    regex_switch!(button,
        r"\[(?<operand>\d+)\]" => Button::Append(operand.parse().ok()?),
        r"\[\*(?<operand>\d+)\]" => Button::Multiply(operand.parse().ok()?),
        r"\[\/(?<operand>\d+)\]" => Button::Divide(operand.parse().ok()?),
        r"\[(?<from>\d+)->(?<to>\d+)\]" => Button::Replace { from: from.to_string(), to: to.to_string() }
        r"\[oct\]" => Button::Octal,
        r"\[bksp\]" => Button::Backspace,
    )
}

fn press(value: u64, button: &Button) -> u64 {
    let new_ans = match button {
        Button::Append(operand) => value * 10_u64.pow(operand.checked_ilog10().unwrap_or(0) + 1) + operand,
        Button::Multiply(operand) => value * operand,
        Button::Divide(operand) => value / operand,
        Button::Replace { from, to } => value.to_string().replace(from, to).parse().unwrap(),
        Button::Octal => format!("{value:o}").parse().unwrap(),
        Button::Backspace => value / 10,
    };

    if new_ans.checked_ilog10().unwrap_or(0) + 1 > 4 {
        value
    } else {
        new_ans
    }
}

fn traverse(seen: &mut HashSet<u64>, value: u64, buttons: &[Button]) {
    for button in buttons {
        let new_value = press(value, button);

        if seen.insert(new_value) {
            traverse(seen, new_value, buttons);
        }
    }
}

fn main() {
    let input = io::stdin().lines().map(Result::unwrap).collect::<String>();

    let buttons = input
        .split_whitespace()
        .map(parse_button)
        .map(Option::unwrap)
        .collect::<Vec<_>>();

    let part1_answer = (1..=3)
        .flat_map(|k| std::iter::repeat_n(buttons.iter(), k).multi_cartesian_product())
        .map(|button_permutation| {
            let mut value = 0;

            for button in &button_permutation {
                value = press(value, button);
            }

            // (button_permutation, value)
            value
        })
        // .unique_by(|(_, value)| *value)
        // .sorted_by_key(|(_, value)| *value)
        // .for_each(|(perm, value)| println!("{value}: {perm:?}"));
        .unique()
        .sum::<u64>();

    println!("{part1_answer}");

    let mut seen = HashSet::new();
    traverse(&mut seen, 0, &buttons);

    let part2_answer = seen.iter().sum::<u64>();

    println!("{part2_answer}");
}
