use std::fs::read_to_string;

const INPUT_FILE: &str = "input.txt";

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Color {
    Wildcard,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Color {
        match c {
            '?' => Color::Wildcard,
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!(),
        }
    }
}

fn parse_sequences(input: &str) -> Vec<Vec<Color>> {
    let mut sequences = Vec::new();
    for line in input.lines() {
        let mut sequence = Vec::new();
        for char in line.chars() {
            let color = Color::from_char(char);
            sequence.push(color);
        }
        sequences.push(sequence);
    }
    sequences
}

fn sequence_repeats(sequence: &[Color], n: usize) -> bool {
    for i in 0..n {
        let mut existing: Option<Color> = None;

        let mut j = i;
        while j < sequence.len() {
            let next = sequence[j];
            j += n;

            if next == Color::Wildcard {
                continue;
            }

            match existing {
                None => {
                    existing = Some(next);
                }
                Some(ex) => {
                    if ex != next {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn shortest_instructions(sequence: &[Color]) -> usize {
    for n in 1..sequence.len() {
        if sequence_repeats(sequence, n) {
            return n;
        }
    }
    sequence.len()
}

fn part1(sequences: &Vec<Vec<Color>>) {
    let mut total = 0;
    for sequence in sequences {
        let instructions = shortest_instructions(sequence);
        total += instructions;
    }
    println!("Sum of minimum instructions: {}", total);
}

fn part2(sequences: Vec<Vec<Color>>) {
    let sequence: Vec<Color> = sequences.into_iter().flatten().collect();
    let instructions = shortest_instructions(&sequence);
    println!("Minimum instructions as single barcode: {}", instructions);
}

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();
    let sequences = parse_sequences(&input);
    part1(&sequences);
    part2(sequences);
}
