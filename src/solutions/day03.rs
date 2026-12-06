use crate::Solve;

pub struct Problem {
    grid: Vec<Vec<char>>,
    max_i: usize,
    max_j: usize,
}
impl Solve for Problem {
    /// Look for boxes bounded by '#'
    fn p1(&mut self) -> i64 {
        let mut count = 0;
        for i in 0..self.grid.len() {
            for j in 0..self.grid[i].len() {
                if self.grid[i][j] == '#' {
                    let min = usize::min(self.grid.len() - i, self.grid[0].len() - j);
                    // Increment ii & jj evenly from i,j for squares
                    for dij in 1..min {
                        if self.grid[i + dij][j] == '#'
                            && self.grid[i][j + dij] == '#'
                            && self.grid[i + dij][j + dij] == '#'
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count as i64
    }

    /// Look for boxes bounded by '#', could be rotated
    fn p2(&mut self) -> i64 {
        let mut count = 0;
        for i in 0..self.grid.len() {
            for j in 0..self.grid[i].len() {
                if self.grid[i][j] == '#' {
                    // Checking squares rotating right, so this is the top vertex if rotated
                    // The next vertex clockwise is always right and down
                    // Offset row 0 is the normal square to max of 1 less than the bottom
                    for di in 0..(self.grid.len() - i - 1) {
                        for dj in 1..(self.grid[0].len() - j) {
                            if j >= di {
                                let right = self.inbound_value(i + di, j + dj);
                                let left = self.inbound_value(i + dj, j - di);
                                let bottom = self.inbound_value(i + di + dj, j - di + dj);
                                if right == Some(true) && left == Some(true) && bottom == Some(true) {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        count as i64
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        let mut grid = Vec::new();
        for line in data {
            grid.push(line.chars().collect::<Vec<char>>());
        }
        let max_i = grid.len();
        let max_j = grid[0].len();
        Problem { grid, max_i, max_j }
    }

    fn inbound_value(&self, i: usize, j: usize) -> Option<bool> {
        if i < self.grid.len() && j < self.grid[0].len() {
            Some(self.grid[i][j] == '#')
        } else {
            None
        }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [30, 196, 415, 2553]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/03_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/03_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/03.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/03.txt")).p2(), ANSWERS[3]); }
}
