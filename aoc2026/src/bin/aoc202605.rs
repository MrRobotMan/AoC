use std::collections::HashSet;

use puzlib::ConvertBase;

fn main() {
    println!("---- 2026: 05 ----");
    let input = "aoc2026/inputs/day05.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

type ModelItem = Op;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Vec<ModelItem> {
    let reader = puzlib::FileReader::new(input);
    reader
        .lines()
        .flat_map(|s| {
            s.replace(['[', ']'], "")
                .split_ascii_whitespace()
                .map(|w| w.into())
                .collect::<Vec<_>>()
        })
        .collect()
}

fn part1(model: &[ModelItem]) -> usize {
    let mut cur = HashSet::from([0]);
    let mut all = HashSet::from([0]);
    for _ in 0..3 {
        cur = get_options(&cur, model);
        all.extend(&cur);
    }
    all.iter().sum::<usize>()
}

fn part2(model: &[ModelItem]) -> usize {
    let mut cur = HashSet::from([0]);
    let mut all = HashSet::from([0]);
    loop {
        let mut added = false;
        cur = get_options(&cur, model)
            .into_iter()
            .filter(|v| v <= &9999)
            .collect();
        for v in cur.iter() {
            if all.insert(*v) {
                added = true;
            };
        }
        if !added {
            break;
        }
    }
    all.iter().sum::<usize>()
}

fn get_options(initial: &HashSet<usize>, options: &[Op]) -> HashSet<usize> {
    initial
        .iter()
        .flat_map(|i| options.iter().map(|op| i.apply(op)))
        .collect()
}

impl Apply for usize {
    fn apply(self, op: &Op) -> Self {
        match op {
            Op::App(n) => self * 10 + n,
            Op::Mul(n) => self * n,
            Op::Div(n) => self / n,
            Op::Conv(n, o) => self
                .to_string()
                .replace(&n.to_string(), &o.to_string())
                .parse()
                .unwrap(),
            Op::Oct => self.convert_base(10, 8),
            Op::Bksp => self / 10,
        }
    }
}

enum Op {
    App(usize),
    Mul(usize),
    Div(usize),
    Conv(u32, u32),
    Oct,
    Bksp,
}

impl From<&str> for Op {
    fn from(value: &str) -> Self {
        let chr = value.chars().nth(0).unwrap();
        match chr {
            'o' => Self::Oct,
            'b' => Self::Bksp,
            '*' => Self::Mul(value[1..].parse().unwrap()),
            '/' => Self::Div(value[1..].parse().unwrap()),
            _ => match value.split_once("->") {
                Some((l, r)) => Self::Conv(l.parse().unwrap(), r.parse().unwrap()),
                None => Self::App(value.parse().unwrap()),
            },
        }
    }
}

trait Apply {
    fn apply(self, op: &Op) -> Self;
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parsing_append() {
        assert_eq!(0.apply(&Op::App(3)), 3);
        assert_eq!(3.apply(&Op::App(3)), 33);
    }

    #[test]
    fn test_parsing_mul() {
        assert_eq!(0.apply(&Op::Mul(11)), 0);
        assert_eq!(123.apply(&Op::Mul(11)), 1353);
    }

    #[test]
    fn test_parsing_div() {
        assert_eq!(118.apply(&Op::Div(7)), 16);
        assert_eq!(16.apply(&Op::Div(7)), 2);
        assert_eq!(2.apply(&Op::Div(7)), 0);
    }

    #[test]
    fn test_parsing_conv() {
        assert_eq!(101.apply(&Op::Conv(1, 8)), 808);
        assert_eq!(0.apply(&Op::Conv(0, 8)), 8);
    }

    #[test]
    fn test_parsing_oct() {
        assert_eq!(123.apply(&Op::Oct), 173);
        assert_eq!(173.apply(&Op::Oct), 255);
    }

    #[test]
    fn test_parsing_bksp() {
        assert_eq!(26.apply(&Op::Bksp), 2);
        assert_eq!(2.apply(&Op::Bksp), 0);
    }

    #[test]
    fn rest_example1() {
        let expected = 4268;
        let model = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn rest_example2() {
        let expected = 35332647;
        let model = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }
}
