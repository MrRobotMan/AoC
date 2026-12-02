fn main() {
    println!("---- 2026: 02 ----");
    let input = "aoc2026/inputs/day02.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Vec<i32> {
    let reader = puzlib::FileReader::new(input);
    reader.chars().map(convert).collect()
}

fn part1(model: &[i32]) -> i32 {
    let mut cur = &0;
    let mut dist = 0;
    for n in model {
        dist += step(cur, n);
        cur = n;
    }
    dist
}

fn part2(_model: &[i32]) -> String {
    "Unsolved".into()
}

fn step(cur: &i32, next: &i32) -> i32 {
    (next - cur - 1).rem_euclid(6) + 1
}

fn convert(chr: char) -> i32 {
    match chr {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 16;
        let model = "obbvb".chars().map(convert).collect::<Vec<_>>();
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }
}
