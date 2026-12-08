
fn main() {
    println!("---- 2026: 08 ----");
    let input = "aoc2026/inputs/day08.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

type Model= Vec<String>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Model {
    let reader = puzlib::FileReader::new(input);
    reader.lines().map(|s| s.to_string()).collect()
}

fn part1(_model: &Model) -> String {
    "Unsolved".into()
}

fn part2(_model: &Model) -> String {
    "Unsolved".into()
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 0;
        let actual = 0;
        assert_eq!(expected, actual);
    }
}
        