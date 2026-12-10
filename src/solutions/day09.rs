use crate::Solve;

enum S {
    Block,
    Force,
    Avail,
}
pub struct Problem {
    grid: Vec<Vec<char>>,
}
impl Solve for Problem {
    /// Fill in obvious connections
    fn p1(&mut self) -> i64 {
        let mut grid = self.grid.clone();
        Problem::fill_grid(&mut grid);

        Problem::calculate(&grid)
    }

    /// Fill in to make a continuous path
    fn p2(&mut self) -> i64 {
        0
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        // Create a grid from the input data with an extra boarder of '#'
        let mut grid: Vec<Vec<char>> = Vec::new();
        grid.push(vec!['#'; data[0].len() + 2]);
        for row in data {
            let mut new_row = vec!['#'];
            new_row.extend(row.chars());
            new_row.push('#');
            grid.push(new_row);
        }
        grid.push(vec!['#'; data[0].len() + 2]);

        Problem { grid }
    }

    fn fill_grid(grid: &mut [Vec<char>]) {
        let mut added = true;

        while added {
            added = false;
            for i in 1..grid.len() - 1 {
                for j in 1..grid[i].len() - 1 {
                    if grid[i][j] == '.' {
                        // Example condition to fill the grid, replace with actual logic
                        added |= Problem::fill_cell(grid, i, j);
                    }
                }
            }
        }
    }

    #[allow(clippy::match_same_arms)]
    fn fill_cell(grid: &mut [Vec<char>], i: usize, j: usize) -> bool {
        let mut added = false;
        if grid[i][j] == '.' {
            // Each neighbor has three states (example looking at the one above):
            // 1. Block (#, -, L, J)
            // 2. Force (|, F, 7)
            // 3. Avail (.)
            let top = Problem::get_top(grid[i - 1][j]);
            let bot = Problem::get_bot(grid[i + 1][j]);
            let lft = Problem::get_lft(grid[i][j - 1]);
            let rgt = Problem::get_rgt(grid[i][j + 1]);

            // 81 options!
            // We only need to worry about 12: 2 forced or 2 blocked

            let val = match (top, bot, lft, rgt) {
                // Force options:
                (S::Force, S::Force, _, _) => '|',
                (_, _, S::Force, S::Force) => '-',
                (S::Force, _, _, S::Force) => 'L',
                (_, S::Force, S::Force, _) => '7',
                (_, S::Force, _, S::Force) => 'F',
                (S::Force, _, S::Force, _) => 'J',
                // Blocked options
                (S::Block, S::Block, _, _) => '-',
                (S::Block, _, S::Block, _) => 'F',
                (S::Block, _, _, S::Block) => '7',
                (_, S::Block, S::Block, _) => 'L',
                (_, S::Block, _, S::Block) => 'J',
                (_, _, S::Block, S::Block) => '|',

                _ => '.',
            };

            if val != '.' {
                grid[i][j] = val;
                added = true;
            }
        }

        added
    }
    fn get_top(c: char) -> S {
        match c {
            '|' | 'F' | '7' => S::Force,
            '.' => S::Avail,
            _ => S::Block,
        }
    }

    fn get_bot(c: char) -> S {
        match c {
            '|' | 'L' | 'J' => S::Force,
            '.' => S::Avail,
            _ => S::Block,
        }
    }

    fn get_lft(c: char) -> S {
        match c {
            '-' | 'F' | 'L' => S::Force,
            '.' => S::Avail,
            _ => S::Block,
        }
    }

    fn get_rgt(c: char) -> S {
        match c {
            '-' | 'J' | '7' => S::Force,
            '.' => S::Avail,
            _ => S::Block,
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn calculate(grid: &[Vec<char>]) -> i64 {
        let mut sum: i64 = 0;
        for i in 1..grid.len() - 1 {
            for j in 1..grid[i].len() - 1 {
                let c = grid[i][j];
                let base = match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                sum += base * i64::try_from(i + 1000 * (j - 1)).expect("grid position exceeds i64");
            }
        }
        sum
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [1_853_455, 0, 0, 0]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/09_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/09_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/09.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/09.txt")).p2(), ANSWERS[3]); }
}
