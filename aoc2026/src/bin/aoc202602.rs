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
        dist += step(*cur, *n);
        cur = n;
    }
    dist
}

fn part2(model: &[i32]) -> usize {
    const LEN: usize = 6;
    let mut counts = [0; LEN];
    for n in model {
        let idx = if *n == 0 { 5 } else { *n as usize - 1 };
        counts[idx] += 1_usize;
    }
    let mut dist = counts
        .iter()
        .fold(0, |acc, n| acc + n.saturating_sub(1) * LEN);
    let mut cur = 0;
    for (i, n) in counts.iter().enumerate().rev() {
        if n != &0 {
            dist += step(cur as i32, i as i32 + 1) as usize;
            cur = (i + 1) % LEN;
        }
    }
    dist
}

fn step(cur: i32, next: i32) -> i32 {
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

    #[test]
    fn test_example2() {
        let expected = 32;
        let model = "rybryb".chars().map(convert).collect::<Vec<_>>();
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example3() {
        let expected = 33;
        let model = "vrvbvg".chars().map(convert).collect::<Vec<_>>();
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example4() {
        let expected = 55;
        let model = "groovyyoyo".chars().map(convert).collect::<Vec<_>>();
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example5() {
        let expected = 103;
        let model = "roygbvroybgvroybgv"
            .chars()
            .map(convert)
            .collect::<Vec<_>>();
        let actual = part2(&model);
        assert_eq!(expected, actual);
    }
}
