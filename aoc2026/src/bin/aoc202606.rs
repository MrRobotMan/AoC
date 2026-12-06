use std::collections::{HashMap, HashSet};

fn main() {
    println!("---- 2026: 06 ----");
    let input = "aoc2026/inputs/day06.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

type ModelItem = HashMap<usize, HashSet<usize>>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> ModelItem {
    let reader = puzlib::FileReader::new(input);
    let mut map: ModelItem = HashMap::new();
    for line in reader.lines() {
        let Some((light, rest)) = line.split_once('-') else {
            panic!("Badly formed line {line}");
        };
        let light_id = light.parse().unwrap();
        let conns = rest
            .split(',')
            .map(|c| c.parse().unwrap())
            .collect::<Vec<_>>();
        let light = map.entry(light_id).or_default();
        light.extend(conns.clone());
        for conn in conns {
            let conn = map.entry(conn).or_default();
            conn.insert(light_id);
        }
    }
    map
}

fn part1(model: &ModelItem) -> usize {
    // Start at corners
    let mut next = model
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect::<HashSet<_>>();
    // Running in from the corners until they all reach the same node only
    // works if there are exactly 4 corners.
    assert_eq!(next.len(), 4);
    let mut visited = next.clone();
    while next.len() > 1 {
        next = wave_front(&visited, &visited, model);
        visited.extend(next.iter().copied());
    }
    *next.iter().next().unwrap()
}

fn part2(_model: &ModelItem) -> String {
    "Unsolved".into()
}

fn wave_front(
    starting: &HashSet<usize>,
    visited: &HashSet<usize>,
    model: &ModelItem,
) -> HashSet<usize> {
    starting
        .iter()
        .flat_map(|light| model[light].iter().filter(|next| !visited.contains(next)))
        .copied()
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 6;
        let model = parse("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }
}
