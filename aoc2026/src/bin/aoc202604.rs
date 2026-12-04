fn main() {
    println!("---- 2026: 04 ----");
    let input = "aoc2026/inputs/day04.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Vec<String> {
    let reader = puzlib::FileReader::new(input);
    reader.lines().map(|s| s.to_owned()).collect()
}

fn part1(model: &[String]) -> usize {
    model.iter().map(instruction).sum::<usize>()
}

fn part2(model: &[String]) -> usize {
    let barcode = model.iter().cloned().collect::<String>();
    instruction(barcode)
}

fn instruction<S: AsRef<str>>(barcode: S) -> usize {
    let barcode = barcode.as_ref().chars().collect::<Vec<_>>();
    let mut instructions = 0;
    'outer: loop {
        instructions += 1;
        let mut buckets = vec!['?'; instructions];
        for (i, c) in barcode.iter().enumerate() {
            let c = *c;
            let index = i % instructions;
            if buckets[index] == '?' && c != '?' {
                buckets[index] = c;
            }
            if buckets[index] != c && c != '?' {
                continue 'outer;
            }
        }
        return instructions;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 16;
        let model = parse("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_short_example() {
        let expected = 2;
        let model = parse("?rv");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example2() {
        let expected = 16;
        let model = parse(
            "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r",
        );
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }
}
