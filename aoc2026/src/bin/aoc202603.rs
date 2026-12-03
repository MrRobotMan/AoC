fn main() {
    println!("---- 2026: 03 ----");
    let input = "aoc2026/inputs/day03.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Vec<Vec<usize>> {
    let reader = puzlib::FileReader::new(input);
    reader
        .lines()
        .map(|line| {
            line.char_indices()
                .filter_map(|(n, c)| if c == '#' { Some(n) } else { None })
                .collect()
        })
        .collect()
}

fn part1(model: &[Vec<usize>]) -> usize {
    let rows = model.len();
    let mut count = 0;
    for (idx, row) in model[..rows - 1].iter().enumerate() {
        if row.is_empty() {
            continue;
        }
        for (c, start) in row[..row.len() - 1].iter().enumerate() {
            for end in row[c + 1..].iter() {
                let dist = end - start;
                // Square can't fit
                if idx + dist >= rows {
                    continue;
                }
                if model[idx + dist].contains(start) && model[idx + dist].contains(end) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(_model: &[Vec<usize>]) -> String {
    "Unsolved".into()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 1;
        let model = parse("#...#\n.....\n.....\n.....\n#...#");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example2() {
        let expected = 1;
        let model = parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example3() {
        let expected = 5;
        let model = parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example4() {
        let expected = 30;
        let model = parse("#####\n#####\n#####\n#####\n#####");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }
}
