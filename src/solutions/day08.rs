use crate::Solve;

pub struct Problem {
    seed: String,
    start: usize,
    length: usize,
}
impl Solve for Problem {
    /// Short Description
    fn p1(&mut self) -> i64 {
        let mut pw = self.seed.clone();
        let mut pos = 1;
        while pw.len() < (self.start + self.length) {
            let substring: Vec<char> = pw.chars().skip(pos - 1).take(pos).collect();
            pw.extend(substring.into_iter().rev());
            pos += 1;
        }
        println!("Password: {}", &pw[(self.start - 1)..(self.start - 1 + self.length)]);
        0
    }

    /// Short Description
    fn p2(&mut self) -> i64 {
        // start + 100000000000000
        0
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        // Seed: abcde
        // Password start: 60
        // Password length: 8
        let seed = data[0].split_whitespace().nth(1).unwrap().to_string();
        let start = data[1].split_whitespace().nth(2).unwrap().parse::<usize>().unwrap();
        let length = data[2].split_whitespace().nth(2).unwrap().parse::<usize>().unwrap();
        Problem { seed, start, length }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [1, 0, 0, 0]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/08_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/08_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/08.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/08.txt")).p2(), ANSWERS[3]); }
}
