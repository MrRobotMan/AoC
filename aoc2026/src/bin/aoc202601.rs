use std::collections::HashMap;

fn main() {
    println!("---- 2026: 01 ----");
    let input = "aoc2026/inputs/day01.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Vec<i32> {
    let reader = puzlib::FileReader::new(input);
    reader
        .lines()
        .map(|n| n.parse().expect("Expecting number. Didn't get one."))
        .collect()
}

fn part1(model: &[i32]) -> i32 {
    let mut counter: HashMap<i32, i32> = HashMap::new();
    for n in model {
        let ent = counter.entry(*n).or_default();
        *ent += 1;
    }
    let mut pairs = counter.into_iter().collect::<Vec<_>>();
    pairs.sort_by_key(|(_, v)| *v);
    pairs[pairs.len() - 3..]
        .iter()
        .fold(1, |acc, (v, _)| acc * *v)
}

fn part2(_model: &[i32]) -> String {
    "Unsolved".into()
}
