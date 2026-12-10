use crate::Solve;
use std::collections::HashMap;

pub struct Problem {
    data: Vec<(i64, i64)>,
}
impl Solve for Problem {
    /// Multiply the top 3 frequency identifiers together
    fn p1(&mut self) -> i64 {
        self.data.iter().take(3).map(|(id, _)| *id).product()
    }

    /// Multiply the bottom 3 frequency identifiers together
    fn p2(&mut self) -> i64 {
        self.data.iter().rev().take(3).map(|(id, _)| *id).product()
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        // Count the frequencies of each identifier
        let mut frequencies: HashMap<i64, i64> = HashMap::new();
        for line in data {
            *frequencies.entry(line.parse::<i64>().unwrap()).or_insert(0) += 1;
        }

        // Sort by frequency
        let mut ranked: Vec<_> = frequencies.into_iter().collect();
        ranked.sort_unstable_by(|(id_a, count_a), (id_b, count_b)| count_b.cmp(count_a).then_with(|| id_a.cmp(id_b)));

        Problem { data: ranked.clone() }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [186_276, 193_050, 41_573_070, 171_338_496];

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/01_test.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/01_test.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/01.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/01.txt")).p2(), ANSWERS[3]); }
}
