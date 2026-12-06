use std::collections::{HashMap, HashSet};

use puzlib::Vec2D;

fn main() {
    println!("---- 2026: 06 ----");
    let input = "aoc2026/inputs/day06.txt";
    println!("Parsing");
    let model = parse(input);
    println!("Part 1: {}", part1(&model));
    println!(
        "Part 2: {}",
        part2(
            &model,
            &[(1, Vec2D(47, 30)), (2, Vec2D(29, 59)), (3, Vec2D(56, 35))],
            2026
        )
    );
}

type ModelItem = HashMap<usize, HashSet<usize>>;

fn parse<S: AsRef<std::path::Path> + std::fmt::Display>(input: S) -> ModelItem {
    let reader = puzlib::FileReader::new(input);
    let mut map: ModelItem = HashMap::new();
    for line in reader.lines() {
        let Some((light, rest)) = line.split_once('-') else {
            panic!("Badly formed line {line}");
        };
        let light_id = light.parse().unwrap();
        let conns = rest
            .split(',')
            .map(|c| c.parse().unwrap())
            .collect::<Vec<_>>();
        let light = map.entry(light_id).or_default();
        light.extend(conns.clone());
        for conn in conns {
            let conn = map.entry(conn).or_default();
            conn.insert(light_id);
        }
    }
    map
}

fn part1(model: &ModelItem) -> usize {
    // Start at corners
    let mut next = model
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect::<HashSet<_>>();
    // Running in from the corners until they all reach the same node only
    // works if there are exactly 4 corners.
    assert_eq!(next.len(), 4);
    let mut visited = next.clone();
    while next.len() > 1 {
        next = wave_front(&visited, &visited, model);
        visited.extend(next.iter().copied());
    }
    *next.iter().next().unwrap()
}

fn part2(
    model: &ModelItem,
    known_coordinates: &[(usize, Vec2D<i32>); 3],
    target: usize,
) -> Vec2D<i32> {
    let grid = make_grid(model);
    let transform = AffineTransform::new(known_coordinates, &grid);
    transform.transform(target)
}

fn make_grid(model: &ModelItem) -> HashMap<usize, Vec2D<i32>> {
    // Unwrap is safe here. From part 1 we have asserted that there are exactly
    // 4 corners. One will be found.
    let corner = model.iter().find(|(_, conn)| conn.len() == 2).unwrap();
    let mut grid = HashMap::from([(*corner.0, Vec2D::default())]);
    let mut to_visit = HashSet::new();
    for (light, location) in corner.1.iter().zip([Vec2D(0, 1), Vec2D(1, 0)]) {
        grid.insert(*light, location);
        to_visit.extend(model[light].iter().filter(|n| !grid.contains_key(n)));
    }
    while !to_visit.is_empty() {
        let mut next = HashSet::new();
        for node in to_visit {
            let others = &model[node];
            let known = others
                .iter()
                .filter(|n| grid.contains_key(n))
                .map(|n| (*n, grid[n]))
                .collect::<Vec<_>>();
            if known.len() == 1 {
                // Edge or corner in row or column 0
                let Vec2D(mut row, mut col): Vec2D<i32> = known[0].1;
                row += row.signum();
                col += col.signum();
                grid.insert(*node, Vec2D(row, col));
            } else {
                // Interior
                let Vec2D(row1, col1) = known[0].1;
                let Vec2D(row2, col2) = known[1].1;
                grid.insert(*node, Vec2D(row1.max(row2), col1.max(col2)));
            };
            next.extend(others.iter().filter(|n| !grid.contains_key(n)));
        }
        to_visit = next;
    }
    grid
}

#[derive(Debug)]
struct AffineTransform<'a> {
    matrix: Matrix2x2,
    offset: Vec2D<i32>,
    model: &'a HashMap<usize, Vec2D<i32>>,
}

impl<'a> AffineTransform<'a> {
    fn new(
        known_coordinates: &[(usize, Vec2D<i32>); 3],
        model: &'a HashMap<usize, Vec2D<i32>>,
    ) -> Self {
        let base = known_coordinates[0].0;
        let Vec2D(d1, d2) = known_coordinates[1].1 - known_coordinates[0].1;
        let Vec2D(d3, d4) = known_coordinates[2].1 - known_coordinates[0].1;
        let Vec2D(d5, d6) = model[&known_coordinates[1].0] - model[&base];
        let Vec2D(d7, d8) = model[&known_coordinates[2].0] - model[&base];
        let world = Matrix2x2::new([[d1, d3], [d2, d4]]);
        let grid = Matrix2x2::new([[d5, d7], [d6, d8]]);
        let determinate = grid.determinate();
        assert!(determinate != 0);
        let matrix = world * grid.adjugate() / determinate;
        let offset = known_coordinates[0].1 - matrix * model[&base];
        Self {
            matrix,
            offset,
            model,
        }
    }

    fn transform(&self, item: usize) -> Vec2D<i32> {
        let old = self.model[&item];
        self.matrix * old + self.offset
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
struct Matrix2x2 {
    mat: [[i32; 2]; 2],
}

impl Matrix2x2 {
    fn new(mat: [[i32; 2]; 2]) -> Self {
        Self { mat }
    }

    fn determinate(&self) -> i32 {
        let m = self.mat;
        m[0][0] * m[1][1] - m[0][1] * m[1][0]
    }

    fn adjugate(&self) -> Self {
        let m = self.mat;
        Self {
            mat: [[m[1][1], -m[0][1]], [-m[1][0], m[0][0]]],
        }
    }
}

impl std::ops::Index<(usize, usize)> for Matrix2x2 {
    type Output = i32;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.mat[row][col]
    }
}

impl std::ops::Mul for Matrix2x2 {
    type Output = Matrix2x2;

    fn mul(self, rhs: Self) -> Self::Output {
        Matrix2x2 {
            mat: [
                [
                    dot(&self.mat[0], &[rhs[(0, 0)], rhs[(1, 0)]]),
                    dot(&self.mat[0], &[rhs[(0, 1)], rhs[(1, 1)]]),
                ],
                [
                    dot(&self.mat[1], &[rhs[(0, 0)], rhs[(1, 0)]]),
                    dot(&self.mat[1], &[rhs[(0, 1)], rhs[(1, 1)]]),
                ],
            ],
        }
    }
}

impl std::ops::Mul<Vec2D<i32>> for Matrix2x2 {
    type Output = Vec2D<i32>;

    fn mul(self, rhs: Vec2D<i32>) -> Self::Output {
        let rhs = [rhs.0, rhs.1];
        Vec2D(dot(&self.mat[0], &rhs), dot(&self.mat[1], &rhs))
    }
}

impl std::ops::Div<i32> for Matrix2x2 {
    type Output = Matrix2x2;

    fn div(self, rhs: i32) -> Self::Output {
        let mut mat = self.mat;
        for row in mat.iter_mut() {
            for val in row.iter_mut() {
                assert_eq!(*val % rhs, 0);
                *val /= rhs;
            }
        }
        Self { mat }
    }
}

fn dot(lhs: &[i32; 2], rhs: &[i32; 2]) -> i32 {
    lhs[0] * rhs[0] + lhs[1] * rhs[1]
}

fn wave_front(
    starting: &HashSet<usize>,
    visited: &HashSet<usize>,
    model: &ModelItem,
) -> HashSet<usize> {
    starting
        .iter()
        .flat_map(|light| model[light].iter().filter(|next| !visited.contains(next)))
        .copied()
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        let expected = 6;
        let model = parse("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3");
        let actual = part1(&model);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_example2() {
        let expected = Vec2D(12, 22);
        let model = parse("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3");
        let actual = part2(
            &model,
            &[(1, Vec2D(11, 20)), (2, Vec2D(10, 22)), (3, Vec2D(12, 20))],
            7,
        );
        assert_eq!(expected, actual);
    }
}
