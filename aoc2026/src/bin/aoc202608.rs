fn main() {
    println!("---- 2026: 08 ----");
    let input = "aoc2026/inputs/day08.txt";
    println!("Parsing");
    let (seed, start, length) = parse(input);
    println!("Part 1: {}", part1(&seed, start, length));
    println!("Part 2: {}", part2(&seed, start, length));
}

type Model = (String, usize, usize);

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Model {
    let reader = puzlib::FileReader::new(input);
    let mut lines = reader.lines();
    (
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .to_string(),
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .parse()
            .unwrap(),
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .to_string()
            .parse()
            .unwrap(),
    )
}

fn part1(seed: &str, start: usize, length: usize) -> String {
    let rounds = rounds_needed(seed.len(), start + length - 1);
    (start - 1..start - 1 + length)
        .map(|i| letter_at_pos(seed, i, &rounds))
        .collect()
}

fn part2(_seed: &str, _start: usize, _length: usize) -> String {
    "Unsolved".into()
}

fn letter_at_pos<'a>(seed: &'a str, index: usize, rounds: &[usize]) -> &'a str {
    let round = rounds
        .iter()
        .position(|r| *r > index)
        .expect("Largest round should always be larger than the index needed.");
    if round == 0 {
        &seed[index..index + 1]
    } else {
        let prev_index = (round - 1..2 * round - 1)
            .rev()
            .nth(index - rounds[round - 1])
            .unwrap();
        letter_at_pos(seed, prev_index, rounds)
    }
}

fn rounds_needed(length: usize, target: usize) -> Vec<usize> {
    let mut res = Vec::new();
    let mut round = 0;
    let mut added = 0;
    while added < target {
        added = length + round * (round + 1) / 2;
        round += 1;
        res.push(added);
    }
    res
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = "dceacbed";
        let actual = part1("abcde", 60, 8);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_letter_at_index() {
        let expected = "a";
        let seed = "abcde";
        let rounds = rounds_needed(seed.len(), 12);
        let actual = letter_at_pos(seed, 12, &rounds);
        assert_eq!(expected, actual);
    }
}
