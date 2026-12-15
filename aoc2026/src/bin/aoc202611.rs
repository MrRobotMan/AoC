use std::collections::BTreeSet;

fn main() {
    println!("---- 2026: 11 ----");
    let input = "aoc2026/inputs/day11.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model, 2026));
    println!("Part 2: {}", part2(&model, 2026));
}

type Model = Vec<Instruction>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Model {
    let reader = puzlib::FileReader::new(input);
    reader.lines().map(|s| s.into()).collect()
}

fn part1(model: &Model, start: i64) -> i64 {
    model.iter().fold(start, |acc, i| i.apply(acc))
}

fn part2(model: &Model, target: i64) -> i64 {
    let options = model.iter().rev().fold(
        BTreeSet::from([RangeInclusive(target, target)]),
        |acc, inst| inst.reverse(acc),
    );
    options.iter().map(RangeInclusive::size).sum::<i64>()
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
struct RangeInclusive(i64, i64);

impl RangeInclusive {
    fn intersect(&self, other: &Self) -> Option<Self> {
        let start = self.0.max(other.0);
        let end = self.1.min(other.1);
        (start <= end).then_some(Self(start, end))
    }

    fn size(&self) -> i64 {
        self.1 - self.0 + 1
    }
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
    op: Op,
    value: i64,
    condition: Option<Condition>,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if let Some(cond) = self.condition
            && !cond.pass(acc)
        {
            return acc;
        };
        match self.op {
            Op::Add => acc + self.value,
            Op::Sub => self.value - acc,
        }
    }

    fn apply_rev(&self, acc: &RangeInclusive) -> RangeInclusive {
        match self.op {
            Op::Add => RangeInclusive(acc.0 - self.value, acc.1 - self.value),
            Op::Sub => RangeInclusive(self.value - acc.1, self.value - acc.0),
        }
    }

    fn reverse(&self, acc: BTreeSet<RangeInclusive>) -> BTreeSet<RangeInclusive> {
        let guard = match self.condition {
            Some(Condition::GreaterThan(n)) => RangeInclusive(n + 1, i64::MAX),
            Some(Condition::LessThan(n)) => RangeInclusive(i64::MIN, n - 1),
            None => RangeInclusive(i64::MIN, i64::MAX),
        };
        let complement = self.condition.map(|c| match c {
            Condition::GreaterThan(n) => RangeInclusive(i64::MIN, n),
            Condition::LessThan(n) => RangeInclusive(n, i64::MAX),
        });
        let mut next = BTreeSet::new();
        for item in acc {
            if let Some(found) = self.apply_rev(&item).intersect(&guard) {
                next.insert(found);
            }
            if let Some(skipped) = complement.and_then(|comp| item.intersect(&comp)) {
                next.insert(skipped);
            }
        }
        let mut merged: BTreeSet<RangeInclusive> = BTreeSet::new();
        for range in next {
            if let Some(last) = merged.pop_last() {
                if range.0 <= last.1 + 1 {
                    merged.insert(RangeInclusive(last.0, last.1.max(range.1)));
                } else {
                    merged.insert(last);
                    merged.insert(range);
                }
            } else {
                merged.insert(range);
            }
        }
        merged
    }
}

impl From<&str> for Instruction {
    fn from(text: &str) -> Self {
        let parts = text.split_ascii_whitespace().collect::<Vec<_>>();
        // [acc, =, acc | num, op, acc | num, if, acc, cond, num]
        // [0,   1, 2,         3,  4,         5,  6,   7,    8]
        let mut instruction = match parts[3] {
            "+" => Instruction {
                op: Op::Add,
                value: parts[4].parse().unwrap(),
                condition: None,
            },
            "-" => Instruction {
                op: Op::Sub,
                value: parts[2].parse().unwrap(),
                condition: None,
            },
            o => panic!("Unkown op {o}"),
        };
        instruction.condition = if parts.len() == 9 {
            let val = parts[8].parse().unwrap();
            match parts[7] {
                ">" => Some(Condition::GreaterThan(val)),
                "<" => Some(Condition::LessThan(val)),
                c => panic!("Expected > or < got {c}"),
            }
        } else {
            None
        };
        instruction
    }
}

#[derive(Debug, Copy, Clone)]
enum Op {
    Add,
    Sub,
}

#[derive(Debug, Copy, Clone)]
enum Condition {
    GreaterThan(i64),
    LessThan(i64),
}
impl Condition {
    fn pass(&self, acc: i64) -> bool {
        match self {
            Condition::GreaterThan(v) => acc > *v,
            Condition::LessThan(v) => acc < *v,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    impl Instruction {
        fn new(op: Op, value: i64, condition: Option<Condition>) -> Self {
            Self {
                op,
                value,
                condition,
            }
        }
    }

    #[test]
    fn test_example1() {
        let expected = 3545;
        let model = parse(
            "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359",
        );
        let actual = part1(&model, 2026);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example2() {
        let expected = 40;
        let model = parse(
            "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359",
        );
        let actual = part2(&model, 2026);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_reversing() {
        let expected = BTreeSet::from([RangeInclusive(2384, 2385)]);
        let model = [
            Instruction::new(Op::Add, -1, Some(Condition::LessThan(2384))),
            Instruction::new(Op::Sub, 4769, Some(Condition::LessThan(2385))),
            Instruction::new(Op::Add, -359, None),
        ];
        let actual = model
            .iter()
            .rev()
            .fold(BTreeSet::from([RangeInclusive(2026, 2026)]), |acc, inst| {
                inst.reverse(acc)
            });
        assert_eq!(actual, expected);
    }
}
