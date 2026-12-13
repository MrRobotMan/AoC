use puzlib::Grid1D;
use std::{collections::HashSet, fmt::Write, str::FromStr};

fn main() {
    println!("---- 2026: 09 ----");
    let input = "aoc2026/inputs/day09.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

type Model = Grid1D<Trace>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Model {
    let reader = puzlib::FileReader::new(input);
    reader.contents().parse().unwrap()
}

fn part1(model: &Model) -> usize {
    let mut board = model.clone();
    loop {
        let next = reduce(&board);
        if next == board {
            break;
        }
        board = next;
    }
    score(&board)
}

fn part2(_model: &Model) -> String {
    "Unsolved".into()
}

fn reduce(board: &Model) -> Model {
    use Trace::*;
    let mut new_board = board.clone();
    for ((row, col), trace) in board.iter() {
        if trace != &Damaged {
            continue;
        }
        let mut available: HashSet<Trace> = HashSet::from_iter(Trace::VALID);
        let neighbors: [Option<&Trace>; 4] = new_board
            .cardinals(row, col)
            .iter()
            .map(|loc| {
                if let Some((r, c)) = loc {
                    new_board.get(*r, *c)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        // Check for forced corners due to blocked neighbors.
        for (i, neighbor) in neighbors.iter().enumerate() {
            let (to_check, remove) = REMOVES[i];
            if to_check.contains(neighbor) {
                for item in remove.iter() {
                    available.remove(item);
                }
            }
        }
        if available.len() == 1 {
            new_board[(row, col)] = *available.iter().next().unwrap();
            continue;
        };
        // Check for forced items due to neighbors requiring it.
        let replacement = match neighbors[..4] {
            //  #  F- FJ FJ  F7
            // #F  |  L  J   J
            [
                _,
                Some(TopRight) | Some(BottomRight) | Some(Horizontal),
                Some(BottomLeft) | Some(BottomRight) | Some(Vertical),
                _,
            ] => Some(Trace::TopLeft),
            // #  -7  L7  F7  F7
            // 7#  |   L   L   J
            [
                _,
                _,
                Some(BottomLeft) | Some(BottomRight) | Some(Vertical),
                Some(TopLeft) | Some(BottomLeft) | Some(Horizontal),
            ] => Some(Trace::TopRight),
            // #L  |  F  7   7
            //  #  L- LJ LJ  L7
            [
                Some(TopLeft) | Some(TopRight) | Some(Vertical),
                Some(TopRight) | Some(BottomRight) | Some(Horizontal),
                _,
                _,
            ] => Some(Trace::BottomLeft),
            // J#  |   F   F   7
            // #  -J  LJ  FJ  FJ
            [
                Some(TopLeft) | Some(TopRight) | Some(Vertical),
                _,
                _,
                Some(TopLeft) | Some(BottomLeft) | Some(Horizontal),
            ] => Some(Trace::BottomRight),
            //  F-J F-7 L-J L-7 L-- F-- --J --7 ---
            [
                _,
                Some(TopRight) | Some(BottomRight) | Some(Horizontal),
                _,
                Some(TopLeft) | Some(BottomLeft) | Some(Horizontal),
            ] => Some(Trace::Horizontal),
            // F F F 7 7 7 | | |
            // | | | | | | | | |
            // J L | J L | J L |
            [
                Some(TopLeft) | Some(TopRight) | Some(Vertical),
                _,
                Some(BottomLeft) | Some(BottomRight) | Some(Vertical),
                _,
            ] => Some(Trace::Vertical),
            _ => None,
        };
        if let Some(tr) = replacement {
            new_board[(row, col)] = tr;
        }
    }
    new_board
}

const REMOVES: [([Option<&Trace>; 5], [Trace; 3]); 4] = [
    // #, J, L, - Remove any option that can go up.
    (
        [
            None,
            Some(&Trace::Obstructed),
            Some(&Trace::BottomLeft),
            Some(&Trace::BottomRight),
            Some(&Trace::Horizontal),
        ],
        [Trace::Vertical, Trace::BottomLeft, Trace::BottomRight],
    ),
    // #, F, L, | Remove any option that can go right.
    (
        [
            None,
            Some(&Trace::Obstructed),
            Some(&Trace::TopLeft),
            Some(&Trace::BottomLeft),
            Some(&Trace::Vertical),
        ],
        [Trace::Horizontal, Trace::TopLeft, Trace::BottomLeft],
    ),
    // #, F, 7, - Remove any option that can go down.
    (
        [
            None,
            Some(&Trace::Obstructed),
            Some(&Trace::TopLeft),
            Some(&Trace::TopRight),
            Some(&Trace::Horizontal),
        ],
        [Trace::Vertical, Trace::TopLeft, Trace::TopRight],
    ),
    // #, 7, J, | Remove any option that can go left.
    (
        [
            None,
            Some(&Trace::Obstructed),
            Some(&Trace::TopRight),
            Some(&Trace::BottomRight),
            Some(&Trace::Vertical),
        ],
        [Trace::Horizontal, Trace::TopRight, Trace::BottomRight],
    ),
];

fn score(grid: &Model) -> usize {
    let width = grid.width();
    let height = grid.height();
    (0..height)
        .flat_map(|r| {
            (0..width).map(move |c| match grid.get(r, c) {
                Some(trace) => trace.score() * (1 + r + c * 1000),
                None => 0,
            })
        })
        .sum::<usize>()
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash)]
enum Trace {
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Damaged,
    Obstructed,
}

impl Trace {
    const VALID: [Self; 6] = [
        Trace::Vertical,
        Trace::Horizontal,
        Trace::TopLeft,
        Trace::TopRight,
        Trace::BottomLeft,
        Trace::BottomRight,
    ];

    fn score(&self) -> usize {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::TopLeft => 5,
            Trace::TopRight => 7,
            Trace::BottomLeft => 11,
            Trace::BottomRight => 13,
            _ => 0,
        }
    }
}

impl std::fmt::Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::TopLeft => 'F',
            Self::TopRight => '7',
            Self::BottomLeft => 'L',
            Self::BottomRight => 'J',
            Self::Obstructed => '#',
            Self::Damaged => '.',
        })
    }
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'L' => Self::BottomLeft,
            'J' => Self::BottomRight,
            '#' => Self::Obstructed,
            '.' => Self::Damaged,
            _ => panic!("Unknown item {value}"),
        }
    }
}

impl FromStr for Trace {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "|" => Ok(Self::Vertical),
            "-" => Ok(Self::Horizontal),
            "F" => Ok(Self::TopLeft),
            "7" => Ok(Self::TopRight),
            "L" => Ok(Self::BottomLeft),
            "J" => Ok(Self::BottomRight),
            "#" => Ok(Self::Obstructed),
            "." => Ok(Self::Damaged),
            _ => Err(format!("Unknown item {s}")),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 290521;
        let model = parse("...#..\n......\nF...F.\nL..7..\n......\n...#..");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example2() {
        let expected = 1853455;
        let model = parse(
            "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........",
        );
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_score() {
        let expected = 290521;
        let model = parse("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
        let actual = score(&model);
        assert_eq!(expected, actual);
    }
}
