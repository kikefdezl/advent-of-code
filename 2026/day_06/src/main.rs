use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

const INPUT_FILE: &str = "input.txt";

#[derive(Debug)]
struct Node {
    id: u32,
    connected_to: HashSet<u32>,
}

impl Node {
    fn is_corner(&self) -> bool {
        self.connected_to.len() == 2
    }
}

fn parse_nodemap(input: &str) -> HashMap<u32, Node> {
    let mut nodes: HashMap<u32, Node> = HashMap::new();
    for line in input.lines() {
        let (first, rest) = line.split_once("-").unwrap();
        let id = first.parse::<u32>().unwrap();
        let others = rest.split(",").map(|r| r.parse::<u32>().unwrap());
        let connected_to = HashSet::from_iter(others);

        if let Some(node) = nodes.get_mut(&id) {
            node.connected_to.extend(connected_to.clone());
        } else {
            nodes.insert(
                id,
                Node {
                    id,
                    connected_to: connected_to.clone(),
                },
            );
        }

        for other in &connected_to {
            if let Some(node) = nodes.get_mut(other) {
                node.connected_to.insert(id);
            } else {
                let connections = HashSet::from([id]);
                nodes.insert(
                    *other,
                    Node {
                        id: *other,
                        connected_to: connections,
                    },
                );
            }
        }
    }
    nodes
}

fn extend_once(nodemap: &HashMap<u32, Node>, nodes: &HashSet<u32>) -> HashSet<u32> {
    let mut new_nodes = HashSet::new();
    for node_id in nodes {
        let node = nodemap.get(node_id).unwrap();
        for connection in &node.connected_to {
            new_nodes.insert(*connection);
        }
    }
    new_nodes
}

fn part1(nodemap: &HashMap<u32, Node>) {
    let corners: HashSet<u32> = nodemap
        .values()
        .filter(|n| n.is_corner())
        .map(|n| n.id)
        .collect();

    let mut nodes = corners;
    loop {
        let new_nodes = extend_once(nodemap, &nodes);
        let added: Vec<&u32> = new_nodes.difference(&nodes).collect();
        if added.len() == 1 {
            println!("Center node is: {}", added[0]);
            return;
        }
        nodes.extend(new_nodes);
    }
}

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();
    let nodes = parse_nodemap(&input);
    part1(&nodes);
}
