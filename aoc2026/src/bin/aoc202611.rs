fn main() {
    println!("---- 2026: 11 ----");
    let input = "aoc2026/inputs/day11.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model, 2026));
    println!("Part 2: {}", part2(&model));
}

type Model = Vec<Instruction>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Model {
    let reader = puzlib::FileReader::new(input);
    reader.lines().map(|s| s.into()).collect()
}

fn part1(model: &Model, start: i64) -> i64 {
    model.iter().fold(start, |acc, i| i.apply(acc))
}

fn part2(_model: &Model) -> String {
    "Unsolved".into()
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
    op: Op,
    value: i64,
    condition: Option<Condition>,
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

    #[test]
    fn test_example1() {
        let expected = 3545;
        let model = parse(
            "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359",
        );
        let actual = part1(&model, 2026);
        assert_eq!(expected, actual);
    }
}
