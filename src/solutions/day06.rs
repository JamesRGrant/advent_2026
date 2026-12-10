use crate::Solve;
use std::collections::HashMap;

pub struct Problem {
    grid: Vec<Vec<u32>>,
}

struct GridTransform {
    matrix: [[i64; 2]; 2],
    offset: (i64, i64),
}

impl GridTransform {
    #[allow(clippy::type_complexity)]
    fn from_anchors(anchors: &[((i64, i64), (i64, i64))]) -> Self {
        let matrices = [
            [[1, 0], [0, 1]],
            [[1, 0], [0, -1]],
            [[-1, 0], [0, 1]],
            [[-1, 0], [0, -1]],
            [[0, 1], [1, 0]],
            [[0, 1], [-1, 0]],
            [[0, -1], [1, 0]],
            [[0, -1], [-1, 0]],
        ];
        let &(source, target) = anchors.first().expect("at least one anchor is required");
        let mut matches = matrices.into_iter().filter_map(|matrix| {
            let mut transform = Self { matrix, offset: (0, 0) };
            let mapped = transform.to_grid(source);
            transform.offset = (target.0 - mapped.0, target.1 - mapped.1);
            anchors
                .iter()
                .all(|&(source, target)| transform.to_grid(source) == target)
                .then_some(transform)
        });
        matches.next().expect("anchors do not describe a grid transform")
    }

    fn to_grid(&self, (x, y): (i64, i64)) -> (i64, i64) {
        (
            self.matrix[0][0] * x + self.matrix[0][1] * y + self.offset.0,
            self.matrix[1][0] * x + self.matrix[1][1] * y + self.offset.1,
        )
    }

    fn to_coordinates(&self, (row, col): (i64, i64)) -> (i64, i64) {
        let row = row - self.offset.0;
        let col = col - self.offset.1;
        (
            self.matrix[0][0] * row + self.matrix[1][0] * col,
            self.matrix[0][1] * row + self.matrix[1][1] * col,
        )
    }
}

impl Solve for Problem {
    /// Find the middle of an orthogonal grid
    fn p1(&mut self) -> i64 {
        i64::from(self.grid[self.grid.len() / 2][self.grid[0].len() / 2])
    }

    /// Transform into a new coordinate system and return a point
    fn p2(&mut self) -> i64 {
        let grid_point = |id| {
            let (row, col) = Problem::find(&self.grid, id);
            (
                i64::try_from(row).expect("grid row exceeds i64"),
                i64::try_from(col).expect("grid column exceeds i64"),
            )
        };
        let transform = GridTransform::from_anchors(&[
            ((47, 30), grid_point(1)),
            ((29, 59), grid_point(2)),
            ((56, 35), grid_point(3)),
        ]);
        let (x, y) = transform.to_coordinates(grid_point(2026));

        x * 100 + y
    }
}
impl Problem {
    fn find(grid: &[Vec<u32>], value: u32) -> (usize, usize) {
        for (i, row) in grid.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                if cell == value {
                    return (i, j);
                }
            }
        }
        panic!("value not found in grid");
    }

    fn build_grid(map: &HashMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
        let width = map.len().isqrt();
        let mut grid = vec![vec![0; width]; width];
        let (&corner, neighbors) = map
            .iter()
            .find(|(_, neighbors)| neighbors.len() == 2)
            .expect("grid has no corner");
        grid[0][0] = corner;
        grid[0][1] = neighbors[0];
        grid[1][0] = neighbors[1];

        for i in 2..width {
            for (row, col, previous, current) in [
                (0, i, grid[0][i - 2], grid[0][i - 1]),
                (i, 0, grid[i - 2][0], grid[i - 1][0]),
            ] {
                grid[row][col] = *map[&current]
                    .iter()
                    .find(|&&node| node != previous && map[&node].len() < 4)
                    .expect("grid boundary is incomplete");
            }
        }

        for row in 1..width {
            for col in 1..width {
                let above = grid[row - 1][col];
                let left = grid[row][col - 1];
                let diagonal = grid[row - 1][col - 1];
                grid[row][col] = *map[&left]
                    .iter()
                    .find(|&&node| node != diagonal && map[&above].contains(&node))
                    .expect("grid interior is incomplete");
            }
        }
        grid
    }

    pub fn new(data: &[String]) -> Self {
        let mut map: HashMap<u32, Vec<u32>> = HashMap::new();

        for line in data {
            let parts: Vec<&str> = line.split('-').collect();
            let source: u32 = parts[0].trim().parse().unwrap();
            let targets: Vec<u32> = parts[1].split(',').map(|s| s.trim().parse().unwrap()).collect();

            for &target in &targets {
                map.entry(source).or_default().push(target);
                map.entry(target).or_default().push(source);
            }
        }
        let grid = Problem::build_grid(&map);

        Problem { grid }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [6, 0, 1079, 3140]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/06_t1.txt")).p1(), ANSWERS[0]); }
    // #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/06_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/06.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/06.txt")).p2(), ANSWERS[3]); }


    #[test]
    fn transforms_points_in_both_directions() {
        let anchors = [
            ((47, 30), (13, 36)),
            ((29, 59), (31, 7)),
            ((56, 35), (4, 31)),
        ];
        let transform = GridTransform::from_anchors(&anchors);
        for (source, target) in anchors {
            assert_eq!(transform.to_grid(source), target);
            assert_eq!(transform.to_coordinates(target), source);
        }
        assert_eq!(transform.to_coordinates((29, 26)), (31, 40));
    }

    #[test]
    fn transforms_swapped_axes() {
        let anchors = [
            ((0, 0), (10, 20)),
            ((2, 1), (11, 18)),
            ((1, 3), (13, 19)),
        ];
        let transform = GridTransform::from_anchors(&anchors);
        assert_eq!(transform.to_grid((4, 5)), (15, 16));
        assert_eq!(transform.to_coordinates((15, 16)), (4, 5));
    }

    #[test]
    #[should_panic(expected = "anchors do not describe a grid transform")]
    fn rejects_inconsistent_anchors() {
        GridTransform::from_anchors(&[((0, 0), (0, 0)), ((1, 0), (2, 0))]);
    }

    #[test]
    #[should_panic(expected = "anchors do not uniquely determine a grid transform")]
    fn rejects_ambiguous_anchors() {
        GridTransform::from_anchors(&[((0, 0), (0, 0)), ((1, 1), (1, 1))]);
    }
}
