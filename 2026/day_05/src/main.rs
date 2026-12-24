use std::{collections::HashSet, fs::read_to_string};

const INPUT_FILE: &str = "input.txt";
const DIGIT_LIMIT: u32 = 4;

enum Op {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Op {
    fn from_str(s: &str) -> Op {
        let inner = s.trim_prefix("[").trim_suffix("]");

        match inner {
            "bksp" => Op::Backspace,
            "oct" => Op::Octal,
            _ => {
                if let Some(v) = inner.strip_prefix("*") {
                    Op::Multiply(v.parse::<u32>().unwrap())
                } else if let Some(v) = inner.strip_prefix("/") {
                    Op::Divide(v.parse::<u32>().unwrap())
                } else if let Some((from, to)) = inner.split_once("->") {
                    Op::Replace(from.parse::<u32>().unwrap(), to.parse::<u32>().unwrap())
                } else {
                    Op::Append(inner.parse::<u32>().unwrap())
                }
            }
        }
    }

    fn apply_on(&self, val: u32) -> u32 {
        let result = match self {
            Op::Append(v) => val * 10 + v,
            Op::Multiply(v) => val * v,
            Op::Divide(v) => val / v,
            Op::Backspace => val / 10,
            Op::Octal => format!("{val:o}").parse::<u32>().unwrap(),
            Op::Replace(from, to) => format!("{val}")
                .replace(&from.to_string(), &to.to_string())
                .parse::<u32>()
                .unwrap(),
        };
        if result >= 10_u32.pow(DIGIT_LIMIT) {
            return val;
        }
        result
    }
}

fn run_ops(numbers: &HashSet<u32>, ops: &[Op]) -> HashSet<u32> {
    let mut new_numbers = HashSet::new();
    for op in ops {
        for number in numbers {
            let result = op.apply_on(*number);
            new_numbers.insert(result);
        }
    }
    new_numbers
}

fn part1(ops: &[Op]) {
    let mut numbers: HashSet<u32> = HashSet::new();
    numbers.insert(0);

    for _ in 0..3 {
        numbers = run_ops(&numbers, ops)
    }
    let sum = numbers.iter().sum::<u32>();
    println!("Sum of numbers after 3 presses: {sum}");
}

fn part2(ops: &[Op]) {
    let mut numbers: HashSet<u32> = HashSet::new();
    numbers.insert(0);

    let mut previous_sum = 0;
    loop {
        numbers = run_ops(&numbers, ops);
        let sum = numbers.iter().sum::<u32>();
        if previous_sum == sum {
            println!("Sum of all possible numbers is {}", sum);
            return;
        }
        previous_sum = sum;
    }
}

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();
    let ops: Vec<Op> = input.split_whitespace().map(Op::from_str).collect();
    part1(&ops);
    part2(&ops);
}
