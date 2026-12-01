use std::collections::HashMap;
use std::fs::read_to_string;

const INPUT_FILE: &str = "input.txt";

fn counts(ids: &[usize]) -> Vec<(usize, usize)> {
    let mut counts = HashMap::new();
    for id in ids {
        counts.entry(*id).and_modify(|e| *e += 1).or_insert(1);
    }
    counts.into_iter().collect()
}

fn parts1and2(ids: &[usize]) {
    let mut counts = counts(ids);
    counts.sort_by_key(|&c| c.1);
    let max3: usize = counts[counts.len() - 3..].iter().map(|c| c.0).product();
    let min3: usize = counts[..3].iter().map(|c| c.0).product();
    println!("3 MOST frequent multiplied: {}", max3);
    println!("3 LEAST frequent multiplied: {}", min3);
}

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();
    let ids: Vec<usize> = input.lines().map(|i| i.parse::<usize>().unwrap()).collect();
    parts1and2(&ids);
}
