use std::fs::read_to_string;

const INPUT_FILE: &str = "input.txt";

enum Tile {
    Tree,
    Ground,
}

impl Tile {
    fn parse(c: char) -> Tile {
        match c {
            '#' => Tile::Tree,
            '.' => Tile::Ground,
            _ => panic!(),
        }
    }

    fn is_ground(&self) -> bool {
        match self {
            Tile::Tree => false,
            Tile::Ground => true,
        }
    }
}

struct Map {
    rows: Vec<Vec<Tile>>,
}

impl Map {
    fn parse(input: &str) -> Map {
        let mut rows = Vec::new();
        for line in input.lines() {
            let mut row = Vec::new();
            for c in line.chars() {
                row.push(Tile::parse(c))
            }
            rows.push(row)
        }
        Map { rows }
    }

    fn get(&self, x: usize, y: usize) -> &Tile {
        &self.rows[y][x]
    }

    fn height(&self) -> usize {
        self.rows.len()
    }

    fn width(&self) -> usize {
        self.rows[0].len()
    }

    fn makes_square(&self, x1: usize, y1: usize, x2: usize, y2: usize) -> bool {
        let x_delta = x2 - x1;
        let y_delta = y2 - y1;

        if y_delta > x2 {
            return false;
        }
        let x3 = x2 - y_delta;
        if y2 + x_delta >= self.height() {
            return false;
        }
        let y3 = y2 + x_delta;

        if x_delta > x3 {
            return false;
        }
        let x4 = x3 - x_delta;
        if y_delta > y3 {
            return false;
        }
        let y4 = y3 - y_delta;

        !(self.get(x3, y3).is_ground() || self.get(x4, y4).is_ground())
    }

    fn count_squares(&self, x1: usize, y1: usize) -> usize {
        if let Tile::Ground = self.get(x1, y1) {
            return 0;
        }

        let mut count = 0;
        for x2 in x1 + 1..self.width() {
            if !self.get(x2, y1).is_ground() && self.makes_square(x1, y1, x2, y1) {
                count += 1;
            }
        }
        count
    }

    fn count_squares_rotated(&self, x1: usize, y1: usize) -> usize {
        if let Tile::Ground = self.get(x1, y1) {
            return 0;
        }

        let mut count = 0;
        for y2 in y1..self.height() {
            for x2 in x1 + 1..self.width() {
                if !self.get(x2, y2).is_ground() && self.makes_square(x1, y1, x2, y2) {
                    count += 1;
                }
            }
        }
        count
    }
}

fn part1(map: &Map) {
    let mut count = 0;
    for y in 0..(map.height()) {
        for x in 0..(map.width()) {
            count += map.count_squares(x, y)
        }
    }
    println!("Total squares: {}", count);
}

fn part2(map: &Map) {
    let mut count = 0;
    for y in 0..(map.height()) {
        for x in 0..(map.width()) {
            count += map.count_squares_rotated(x, y)
        }
    }
    println!("Total squares with rotations: {}", count);
}

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();
    let map = Map::parse(&input);

    part1(&map);
    part2(&map);
}
