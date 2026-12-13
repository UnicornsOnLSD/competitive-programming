use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    io,
};

fn fill_distance(from: u64, distances: &mut BTreeMap<u64, u64>, map: &HashMap<u64, HashSet<u64>>) {
    let mut queue = VecDeque::new();
    for neighbour in map.get(&from).unwrap() {
        queue.push_back((*neighbour, 1));
    }

    let mut visited = HashSet::new();

    while let Some((node, travelled)) = queue.pop_front() {
        if !visited.insert(node) {
            continue;
        }

        if let Some(entry) = distances.get_mut(&node) {
            *entry = (*entry).min(travelled)
        } else {
            distances.insert(node, travelled);
        }

        for neighbour in map.get(&node).unwrap() {
            queue.push_back((*neighbour, travelled + 1));
        }
    }
}

fn main() {
    let input = io::stdin()
        .lines()
        .map(Result::unwrap)
        .map(|line| {
            let (from_str, to_str) = line.split_once('-').unwrap();

            // not strictly required for this question to convert to ints, but
            // easier to deal with lifetimes
            let from = from_str.parse::<u64>().unwrap();

            let tos = to_str
                .split(',')
                .map(|to| to.parse::<u64>().unwrap())
                .collect::<Vec<_>>(); // would be cool to not collect here

            (from, tos)
        })
        .fold(HashMap::new(), |mut acc, (from, tos)| {
            let from_entry = acc.entry(from).or_insert(HashSet::new());

            for to in &tos {
                from_entry.insert(*to);
            }

            for to in tos {
                acc.entry(to).or_default().insert(from);
            }

            acc
        });

    // Corners are nodes with two edges - look at the example :D
    let corners = input
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .collect::<Vec<_>>();

    let mut distances = BTreeMap::new();

    for &(corner, _) in &corners {
        fill_distance(*corner, &mut distances, &input);
    }

    // BFS will also mark corners as the same distance, at least in the example
    for &(corner, _) in &corners {
        distances.remove(corner);
    }

    let part1_answer = distances
        .iter()
        .max_by_key(|(_, distance)| **distance)
        .map(|(node, _)| *node)
        .unwrap();

    println!("{part1_answer}");
}
