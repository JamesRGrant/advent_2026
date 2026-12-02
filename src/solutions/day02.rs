use crate::Solve;

// Circular loop is ['r', 'o', 'y', 'g', 'b', 'v'] of length 6
pub struct Problem {
    waypoints: Vec<char>,
}
impl Solve for Problem {
    /// Count the distance though the circular arrangement of characters given waypoints
    fn p1(&mut self) -> i64 {
        let mut pos = 0;
        let mut distance = 0;

        for c in self.waypoints.iter() {
            let target = match *c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("Invalid character"),
            };
            let hop = (target + 6 - pos) % 6;
            let hop = if hop == 0 { 6 } else { hop } as i64;
            distance += hop;
            pos = target;
        }

        distance
    }

    /// Rearrange the waypoints to maximize the distance through the circular arrangement of characters
    fn p2(&mut self) -> i64 {
        let mut char_counts: Vec<i64> = [0; 6].to_vec();
        for c in self.waypoints.iter() {
            let index = match *c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("Invalid character"),
            };
            char_counts[index] += 1;
        }

        // Start with the 'r's (because each is the max 6)
        let mut distance = char_counts[0] * 6;

        // Go backwards through the circular arrangement (maximizes the first hop to the next number)
        // println!("{:?}", char_counts);

        let mut pos = 5;
        let mut first_hop = 5;
        while pos > 0 {
            if char_counts[pos] > 0 {
                distance += first_hop;
                distance += 6 * (char_counts[pos] - 1);
                first_hop = 5;
            } else {
                first_hop -= 1;
            }
            pos -= 1;
        }

        // let mut pos = 6;
        // while pos > 1 {
        //     // find the next
        //     for i in (1..pos).rev() {
        //         if char_counts[i] > 0 {
        //             // First hop
        //             distance += (6 - (pos - i)) as i64;
        //             // The rest in this bucket
        //             distance += (char_counts[i] - 1) * 6 as i64;
        //             pos = i;
        //             break;
        //         }
        //     }
        // }
        //6413 is too low
        distance
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        Problem {
            waypoints: data.iter().flat_map(|s| s.chars()).collect(),
        }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [16, 32, 3963, 6427];

    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/02_test.txt")).p1(), ANSWERS[0]); }
    #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/02_test.txt")).p2(), ANSWERS[1]); }
    #[test] fn f1() { assert_eq!(Problem::new(&load_file("input/02.txt")).p1(), ANSWERS[2]); }
    #[test] fn f2() { assert_eq!(Problem::new(&load_file("input/02.txt")).p2(), ANSWERS[3]); }
}
