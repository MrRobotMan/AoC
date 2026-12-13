use std::fmt::Write;

use puzlib::{Graph, Grid1D, bfs};

fn main() {
    println!("---- 2026: 10 ----");
    let input = "aoc2026/inputs/day10.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!("Part 2: {}", part2(&model));
}

type Model = Vec<Grid1D<Element>>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> Model {
    let reader = puzlib::FileReader::new(input);
    reader
        .contents()
        .split("\n\n")
        .map(|rec| rec.parse().unwrap())
        .collect()
}

fn part1(model: &Model) -> usize {
    let mut res = Vec::new();
    for region in model {
        let mut total = 0;
        let starts = region
            .iter()
            .filter_map(|(p, e)| if e == &Element::Robot { Some(p) } else { None })
            .collect::<Vec<_>>();
        let targets = region
            .iter()
            .filter_map(|(p, e)| {
                if e == &Element::Shelter {
                    Some(p)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for s in &starts {
            let mut f = Vec::new();
            for t in &targets {
                if let Some(res) = bfs(
                    s,
                    &GraphSolver {
                        graph: region,
                        target: t,
                    },
                ) {
                    f.push(res.len() - 1);
                };
            }
            assert_eq!(f.len(), 1);
            total += f[0];
        }
        res.push(total);
    }
    res.iter().product::<usize>()
}

fn part2(_model: &Model) -> String {
    "Unsolved".into()
}

#[derive(Debug, Clone)]
struct GraphSolver<'a> {
    graph: &'a Grid1D<Element>,
    target: &'a (usize, usize),
}

impl<'a> Graph for GraphSolver<'a> {
    type Node = (usize, usize);

    fn height(&self) -> usize {
        self.graph.height()
    }

    fn width(&self) -> usize {
        self.graph.width()
    }

    fn moves(&self, node: &Self::Node) -> Vec<Self::Node> {
        let (row, col) = *node;
        self.graph
            .cardinals(row, col)
            .iter()
            .filter_map(|n| {
                if let Some((r, c)) = *n
                    && (self.graph.get(r, c) == Some(&Element::Path)
                        || self.graph.get(r, c) == Some(&Element::Shelter))
                {
                    Some((r, c))
                } else {
                    None
                }
            })
            .collect()
    }

    fn is_done(&self, node: &Self::Node) -> bool {
        self.target == node
    }
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
enum Element {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl From<char> for Element {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => panic!("Unknown element {value}"),
        }
    }
}

impl std::fmt::Display for Element {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Self::Path => '.',
            Self::Crystal => '#',
            Self::Robot => '@',
            Self::Shelter => 'S',
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 48384;
        let model = parse(
            r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#,
        );
        for r in model.iter() {
            println!("{r}");
        }
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }
}
