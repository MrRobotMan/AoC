use puzlib::Vec2D;
use std::collections::HashMap;

fn main() {
    println!("---- 2026: 07 ----");
    let input = "aoc2026/inputs/day07.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

type ModelItem = HashMap<String, LocationInstruction>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> ModelItem {
    let reader = puzlib::FileReader::new(input);
    reader
        .lines()
        .map(|s| {
            let (key, rest) = s.split_once(" is ").unwrap();
            (key.to_string(), rest.into())
        })
        .collect()
}

fn part1(model: &ModelItem) -> Vec2D<i32> {
    get_location("SHOVEL", model)
}

fn part2(_model: &ModelItem) -> String {
    "Unsolved".into()
}

fn get_location(target: &str, model: &ModelItem) -> Vec2D<i32> {
    match model.get(target) {
        Some(LocationInstruction::At(loc)) => *loc,
        Some(LocationInstruction::Offset(dist, name)) => get_location(name, model) + *dist,
        Some(LocationInstruction::Between(n1, n2)) => {
            let loc1 = get_location(n1, model);
            let loc2 = get_location(n2, model);
            let Vec2D(a, b) = loc1 + loc2;
            Vec2D(a / 2, b / 2)
        }
        None => panic!("Can't find {target} in model"),
    }
}

#[derive(Debug)]
enum LocationInstruction {
    At(Vec2D<i32>),
    Offset(Vec2D<i32>, String),
    Between(String, String),
}

impl From<&str> for LocationInstruction {
    fn from(text: &str) -> Self {
        let mut parts = text.split_ascii_whitespace();
        match parts.next() {
            Some("at") => Self::At(
                parts
                    .next()
                    .unwrap()
                    .split_once(',')
                    .map(|(a, b)| Vec2D(a.parse().unwrap(), b.parse().unwrap()))
                    .unwrap(),
            ),
            Some("between") => {
                let a = parts.next().unwrap().to_string();
                parts.next(); // And
                let b = parts.next().unwrap().to_string();
                Self::Between(a, b)
            }
            Some(point) => {
                let point = point
                    .split_once(',')
                    .map(|(a, b)| Vec2D(a.parse().unwrap(), b.parse().unwrap()))
                    .unwrap();
                parts.next(); // From
                let other = parts.next().unwrap().to_string();
                Self::Offset(point, other)
            }
            _ => panic!("Bad text {text}"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = Vec2D(10185, 13797);
        let model = parse(
            r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#,
        );
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }
}
