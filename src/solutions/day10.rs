use crate::Solve;

pub struct Problem {
    data: Vec<String>,
}
impl Solve for Problem {
    /// Short Description
    fn p1(&mut self) -> i64 {
        i64::try_from(self.data.len()).expect("data length exceeds i64")
    }

    /// Short Description
    fn p2(&mut self) -> i64 {
        0
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        Problem { data: data.to_vec() }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [0, 0, 0, 0]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/10_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/10_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/10.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/10.txt")).p2(), ANSWERS[3]); }
}
