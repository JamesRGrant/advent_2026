use crate::Solve;
use std::collections::HashSet;

enum Op {
    Bck,
    Oct,
    Mul(u64),
    Div(u64),
    App(u64),
    Rpl(u64, u64),
}

pub struct Problem {
    ops: Vec<Op>,
}
impl Solve for Problem {
    /// Run 3 operations, sum unique answers
    fn p1(&mut self) -> i64 {
        let mut nums: HashSet<u64> = HashSet::new();
        nums.insert(0);
        for _i in 0..3 {
            let mut to_add = Vec::new();
            for x in &nums {
                for op in &self.ops {
                    to_add.push(Problem::press_op(*x, op, false));
                }
            }
            nums.extend(to_add);
        }

        nums.iter().map(|&x| x as i64).sum::<i64>()
    }

    /// Run infinite operations (stop when no new), trim any numbers exceeding four digits, sum unique answers
    fn p2(&mut self) -> i64 {
        let mut nums: HashSet<u64> = HashSet::new();
        nums.insert(0);
        for _i in 0..20 {
            let cnt = nums.len();
            let mut to_add = Vec::new();
            for x in &nums {
                for op in &self.ops {
                    to_add.push(Problem::press_op(*x, op, true));
                }
            }
            nums.extend(to_add);
            if cnt == nums.len() {
                break;
            }
        }

        nums.iter().map(|&x| x as i64).sum::<i64>()
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        let inst: Vec<String> = data[0]
            .replace('[', "")
            .replace(']', "")
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let mut ops = Vec::new();
        for s in &inst {
            let key = s.chars().nth(0).unwrap();
            match key {
                'b' => ops.push(Op::Bck),
                'o' => ops.push(Op::Oct),
                '*' => {
                    let mut tmp = s.clone();
                    tmp.remove(0);
                    let num: u64 = tmp.trim().parse().expect("Not a valid number");
                    ops.push(Op::Mul(num));
                }
                '/' => {
                    let mut tmp = s.clone();
                    tmp.remove(0);
                    let num: u64 = tmp.trim().parse().expect("Not a valid number");
                    ops.push(Op::Div(num));
                }
                _ => {
                    let nums: Vec<&str> = s.split("->").collect();
                    if nums.len() == 1 {
                        let num: u64 = s.trim().parse().expect("Not a valid number");
                        ops.push(Op::App(num));
                    } else {
                        let num1: u64 = nums[0].trim().parse().expect("Not a valid number");
                        let num2: u64 = nums[1].trim().parse().expect("Not a valid number");
                        ops.push(Op::Rpl(num1, num2));
                    }
                }
            }
        }

        Problem { ops }
    }

    fn press_op(start: u64, op: &Op, limit_to_four: bool) -> u64 {
        let end = match op {
            Op::Bck => start / 10,
            Op::Oct => format!("{:o}", start).parse().unwrap_or(0),
            Op::Mul(num) => start * num,
            Op::Div(num) => start / num,
            Op::App(num) => start * 10 + num,
            Op::Rpl(num1, num2) => {
                let s = start.to_string().replace(&num1.to_string(), &num2.to_string());
                s.parse().unwrap_or(0)
            }
        };
        if limit_to_four && end > 9999 {
            start
        } else {
            end
        }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [4268, 35_332_647, 19_034, 41_401_153]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/05_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/05_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/05.txt")).p1(), ANSWERS[2]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/05.txt")).p2(), ANSWERS[3]); }

    // #[test] fn bksp() { assert_eq!(Problem::press("23".to_string(), &"bksp".to_string(),false), "2".to_string());}
    // #[test] fn oct() { assert_eq!(Problem::press("123".to_string(), &"oct".to_string(),false), "173".to_string());}
    // #[test] fn mult() { assert_eq!(Problem::press("3".to_string(), &"*2".to_string(),false), "6".to_string());}
    // #[test] fn div() { assert_eq!(Problem::press("9".to_string(), &"/2".to_string(),false), "4".to_string());}
    // #[test] fn append() { assert_eq!(Problem::press("9".to_string(), &"2".to_string(),false), "92".to_string());}
    // #[test] fn replace() { assert_eq!(Problem::press("92".to_string(), &"2->4".to_string(),false), "94".to_string());}
    // #[test] fn append4() { assert_eq!(Problem::press("1234".to_string(), &"5".to_string(),true), "1234".to_string());}

}
