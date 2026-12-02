use std::collections::HashMap;
use std::fs::read_to_string;

const INPUT_FILE: &str = "input.txt";
const N_POINTS: usize = 6;

#[rustfmt::skip]
#[derive(Hash, Eq, PartialEq, Clone, Copy)]
enum Waypoint { R, O, Y, G, B, V }

impl Waypoint {
    fn from_char(c: char) -> Waypoint {
        match c {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            _ => panic!(),
        }
    }

    fn distance_to(&self, other: &Waypoint) -> usize {
        let mut dist = N_POINTS + other.index() - self.index();
        if dist > N_POINTS {
            dist -= N_POINTS
        }
        dist
    }

    fn furthest_next(&self, available: &[Waypoint]) -> Waypoint {
        let mut max_dist = 0;
        let mut furthest = Waypoint::R;
        for waypoint in available {
            let dist = self.distance_to(waypoint);
            if dist > max_dist {
                max_dist = dist;
                furthest = *waypoint;
            }
        }
        furthest
    }

    fn index(&self) -> usize {
        *self as usize
    }
}

fn count(program: &[Waypoint]) -> HashMap<Waypoint, usize> {
    let mut counts = HashMap::new();
    for way in program {
        counts.entry(*way).and_modify(|e| *e += 1).or_insert(1);
    }
    counts
}

fn part1(program: &[Waypoint]) {
    let mut total = 0;
    let mut current = program.first().unwrap();
    for next in program.iter().skip(1) {
        total += current.distance_to(next);
        current = next
    }
    println!("Total distance: {}", total)
}

fn part2(program: Vec<Waypoint>) {
    let counts = count(&program);

    let mut to_visit = program.clone();
    to_visit.dedup();

    let mut current = Waypoint::R;
    let mut total = 0;

    while !to_visit.is_empty() {
        let next = current.furthest_next(&to_visit);
        let dist = current.distance_to(&next);
        total += dist;
        total += (counts.get(&next).unwrap() - 1) * N_POINTS;
        current = next;
        to_visit.retain(|w| *w != current);
    }

    println!("Total distance rearranged: {}", total)
}

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();
    let program: Vec<Waypoint> = input.trim().chars().map(Waypoint::from_char).collect();
    part1(&program);
    part2(program);
}
