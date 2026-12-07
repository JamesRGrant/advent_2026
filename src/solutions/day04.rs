use crate::Solve;

pub struct Problem {
    data: Vec<String>,
}
impl Solve for Problem {
    /// Find the shortest valid instruction to repeat and be valid
    fn p1(&mut self) -> i64 {
        let mut instructions = 0;
        for line in &self.data {
            for i in 1..line.len() + 1 {
                if Problem::valid(&line, i) {
                    // println!("{i}  {line}");
                    instructions += i;
                    break;
                }
            }
        }

        instructions.try_into().unwrap()
    }

    /// Short Description
    fn p2(&mut self) -> i64 {
        let mut super_string = String::new();
        for line in &self.data {
            super_string.push_str(line);
        }
        for i in 1..super_string.len() + 1 {
            if Problem::valid(&super_string, i) {
                return i.try_into().unwrap();
            }
        }
        0
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        Problem { data: data.to_vec() }
    }

    pub fn valid(line: &String, len: usize) -> bool {
        for i in 0..len {
            let mut inst = line.chars().nth(i).unwrap();

            // Check the rest
            for i in ((i + len)..line.len()).step_by(len) {
                let test = line.chars().nth(i).unwrap();
                if inst == '?' {
                    inst = test;
                } else if test != '?' {
                    if test != inst {
                        return false;
                    }
                }
            }
        }
        true
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [16, 16, 8064, 1640]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/04_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/04_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/04.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/04.txt")).p2(), ANSWERS[3]); }

    //7240 too low
}
