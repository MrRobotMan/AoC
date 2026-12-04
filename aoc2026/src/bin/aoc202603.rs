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

fn part2(model: &[Vec<usize>]) -> usize {
    let rows = model.len();
    let mut count = 0;
    for (idx, row) in model[..rows - 1].iter().enumerate() {
        if row.is_empty() {
            continue;
        }
        for start in row[..row.len()].iter() {
            for (r, other) in model.iter().enumerate().skip(idx) {
                for end in other.iter() {
                    if end <= start {
                        continue;
                    }
                    let x_dist = end - start;
                    let y_dist = r - idx;
                    if *start < y_dist || idx + y_dist + x_dist >= rows {
                        continue;
                    }
                    if model[idx + x_dist].contains(&(*start - y_dist))
                        && model[idx + x_dist + y_dist].contains(&(*end - y_dist))
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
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

    #[test]
    fn test_example6() {
        let expected = 1;
        let model = parse(".#...\n....#\n.....\n#....\n...#.");
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example7() {
        let expected = 5;
        let model = parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#");
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }
}
