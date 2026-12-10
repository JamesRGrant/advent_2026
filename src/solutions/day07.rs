use crate::Solve;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    name: String,
    x: i32,
    y: i32,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Between {
    mid: String,
    a: String,
    b: String,
}
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Relative {
    source: String,
    target: String,
    dx: i32,
    dy: i32,
}

pub struct Problem {
    points: Vec<Point>,
    between: Vec<Between>,
    relative: Vec<Relative>,
}
impl Solve for Problem {
    /// Find a node
    fn p1(&mut self) -> i64 {
        let (x, y) = self.find_point("SHOVEL", &[]);
        (x * 100_000 + y).into()
    }

    /// Find a node (hard)
    fn p2(&mut self) -> i64 {
        let (x, y) = self.find_point("X", &[]);
        i64::from(x * 100_000 + y)
        //10292,14807
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        let mut points: Vec<Point> = Vec::new();
        let mut between: Vec<Between> = Vec::new();
        let mut relative: Vec<Relative> = Vec::new();

        for line in data {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts[1] == "is" && parts[2] == "at" {
                // A is at 10606,13707
                let name = parts[0].to_string();
                let xy: Vec<i32> = parts[3].split(',').map(|s| s.parse().unwrap()).collect();
                points.push(Point {
                    name,
                    x: xy[0],
                    y: xy[1],
                });
            } else if parts[1] == "is" && parts[2] == "between" {
                // D is between E and B
                let mid = parts[0].to_string();
                let a = parts[3].to_string();
                let b = parts[5].to_string();
                between.push(Between { mid, a, b });
            } else if parts[1] == "is" && parts[2] != "at" {
                // B is +17,-161 from A
                let source = parts[0].to_string();
                let distance: Vec<&str> = parts[2].split(',').collect();
                let dx: i32 = distance[0].parse().unwrap();
                let dy: i32 = distance[1].parse().unwrap();
                let target = parts[4].to_string();
                let relative_entry = Relative { source, target, dx, dy };
                relative.push(relative_entry);
            }
        }
        while Problem::clean_aliases(&mut points, &mut between, &mut relative)
            || Problem::collapse_relative(&mut points, &mut relative)
            || Problem::collapse_between(&mut points, &mut between)
        {}
        // println!(
        //     "P: {}, B: {}, R: {} - Final",
        //     points.len(),
        //     between.len(),
        //     relative.len()
        // );

        Problem {
            points,
            between,
            relative,
        }
    }

    fn get_point_location(points: &Vec<Point>, name: &str) -> Option<(i32, i32)> {
        for point in points {
            if point.name == name {
                return Some((point.x, point.y));
            }
        }
        None
    }

    fn find_point(&self, name: &str, avoid: &[&str]) -> (i32, i32) {
        let mut new_avoid: Vec<&str> = avoid.to_vec();
        new_avoid.push(name);

        // If the point exists, return the coordinates
        if let Some((x, y)) = Problem::get_point_location(&self.points, name) {
            // println!("Found {name} at {x},{y}");
            return (x, y);
        }

        // The point may be inbetween known (or further linked) points
        for i in &self.between {
            if i.mid == name {
                // println!("Found {name} btw {} and {} ", i.a, i.b);
                let (ax, ay) = self.find_point(&i.a, &new_avoid.clone());
                let (bx, by) = self.find_point(&i.b, &new_avoid.clone());
                if (ax, ay) != (-1, -1) || (bx, by) != (-1, -1) {
                    // println!("Found {name} btw {} {ax},{ay} and {} {bx}{by}", i.a, i.b);
                    return (i32::midpoint(ax, bx), i32::midpoint(ay, by));
                }
            }
        }

        // The point may be defined relative to another point
        for i in &self.relative {
            // Avoid looping back to yourself
            if avoid.contains(&i.source.as_str()) || avoid.contains(&i.target.as_str()) {
                continue;
            }
            if i.source == name {
                // println!("{name} is relative to {} ", i.target);
                let (rx, ry) = self.find_point(&i.target, &new_avoid.clone());

                // println!("  {} at {rx} {ry}", i.target);
                if (rx, ry) != (-1, -1) {
                    return (rx + i.dx, ry + i.dy);
                }
            }
        }
        // println!("Looking for {name} in reverse, avoiding {avoid:?}");
        for i in &self.relative {
            // println!("{name}->{target}");
            if avoid.contains(&i.source.as_str()) || avoid.contains(&i.target.as_str()) {
                continue;
            }
            if i.target == name {
                // println!(
                //     "Found reverse entry: {}->{}, dx = {}, dy = {}",
                //     i.source, i.target, i.dx, i.dy
                // );
                let (rx, ry) = self.find_point(&i.source, &new_avoid.clone());
                // println!("{} at {rx},{ry}", i.source);
                if (rx, ry) != (-1, -1) {
                    return (rx - i.dx, ry - i.dy);
                }
            }
        }

        (-1, -1)
    }

    // fn optimize(&mut self) {
    //     println!(
    //         "Optimizing... P: {} B: {} R: {}",
    //         self.points.len(),
    //         self.between.len(),
    //         self.relative.len()
    //     );
    //     while self.collapse_relative() || self.collapse_between() || self.collapse_double() {}
    // }

    fn collapse_relative(points: &mut Vec<Point>, relatives: &mut Vec<Relative>) -> bool {
        let mut to_remove = Vec::new();

        // Look for relatives where we know the target or the source point
        // Rust voodoo: dereference the &mut Vec, and then use & to get the iterator
        for i in &*relatives {
            if let Some((px, py)) = Problem::get_point_location(points, &i.target) {
                to_remove.push(i.clone());
                points.push(Point {
                    name: i.source.clone(),
                    x: px + i.dx,
                    y: py + i.dy,
                });
            } else if let Some((px, py)) = Problem::get_point_location(points, &i.source) {
                to_remove.push(i.clone());
                points.push(Point {
                    name: i.target.clone(),
                    x: px - i.dx,
                    y: py - i.dy,
                });
            }
        }

        for r in &to_remove {
            if let Some(pos) = relatives.iter().position(|x| x == r) {
                relatives.remove(pos);
            }
        }

        for i in &to_remove {
            for j in &to_remove {
                if i.source == j.target && i.target == j.source {
                    println!("WHATDA !!");
                }
            }
        }

        !to_remove.is_empty()
    }

    fn collapse_between(points: &mut Vec<Point>, between: &mut Vec<Between>) -> bool {
        let mut to_remove = Vec::new();
        // Look for relatives where we know the target or the source point
        for i in &*between {
            let pm = Problem::get_point_location(points, &i.mid);
            let pa = Problem::get_point_location(points, &i.a);
            let pb = Problem::get_point_location(points, &i.b);

            match (pm, pa, pb) {
                (Some(_), Some(_), Some(_)) => to_remove.push(i.clone()),
                (Some((mx, my)), Some((ax, ay)), None) => {
                    to_remove.push(i.clone());
                    points.push(Point {
                        name: i.b.clone(),
                        x: mx + (mx - ax),
                        y: my + (my - ay),
                    });
                }
                (Some((mx, my)), None, Some((bx, by))) => {
                    to_remove.push(i.clone());
                    points.push(Point {
                        name: i.a.clone(),
                        x: mx - (bx - mx),
                        y: my - (by - my),
                    });
                }
                (None, Some((ax, ay)), Some((bx, by))) => {
                    to_remove.push(i.clone());
                    points.push(Point {
                        name: i.mid.clone(),
                        x: i32::midpoint(ax, bx),
                        y: i32::midpoint(ay, by),
                    });
                }
                _ => {}
            }
        }
        for r in &to_remove {
            if let Some(pos) = between.iter().position(|x| x == r) {
                between.remove(pos);
            }
        }

        // Remove duplicate, reverse betweens
        let mut to_delete = Vec::new();
        for i in &*between {
            for j in &*between {
                if i.a == j.b && i.b == j.a && i.mid == j.mid {
                    to_delete.push(j.clone());
                }
            }
        }
        for d in &to_delete {
            if let Some(pos) = between.iter().position(|x| x == d) {
                between.remove(pos);
            }
        }

        !to_remove.is_empty() || !to_delete.is_empty()
    }

    fn clean_aliases(points: &mut Vec<Point>, between: &mut Vec<Between>, relative: &mut Vec<Relative>) -> bool {
        let mut something_swapped = false;
        let mut changed = true;
        while changed {
            changed = false;

            while let Some((mut old, mut new)) = Problem::find_btw_alias(between) {
                if old == "X" {
                    println!("AVOID X-------------------------");
                    let tmp = old.clone();
                    old.clone_from(&new);
                    new.clone_from(&tmp);
                }

                Problem::swap_name(points, between, relative, &old, &new);
                changed = true;
                something_swapped = true;
            }
            while let Some((mut old, mut new)) = Problem::find_rel_alias(relative) {
                if old == "X" {
                    println!("AVOID X-------------------------");
                    let tmp = old.clone();
                    old.clone_from(&new);
                    new.clone_from(&tmp);
                }

                Problem::swap_name(points, between, relative, &old, &new);
                changed = true;
                something_swapped = true;
            }
        }
        if something_swapped {
            points.sort_unstable();
            points.dedup();
            between.sort_unstable();
            between.dedup();
            relative.sort_unstable();
            relative.dedup();
        }

        something_swapped
    }

    fn find_btw_alias(btw: &Vec<Between>) -> Option<(String, String)> {
        for i in btw {
            for j in btw {
                if ((i.a == j.a && i.b == j.b) || (i.a == j.b && i.b == j.a)) && i.mid != j.mid {
                    return Some((i.mid.clone(), j.mid.clone()));
                } else if i.a == j.a && i.b != j.b && i.mid == j.mid {
                    return Some((i.b.clone(), j.b.clone()));
                } else if i.a == j.b && i.b != j.a && i.mid == j.mid {
                    return Some((i.b.clone(), j.a.clone()));
                } else if i.b == j.b && i.a != j.a && i.mid == j.mid {
                    return Some((i.a.clone(), j.a.clone()));
                } else if i.b == j.a && i.a != j.b && i.mid == j.mid {
                    return Some((i.a.clone(), j.b.clone()));
                }
            }
        }
        None
    }

    fn find_rel_alias(rel: &Vec<Relative>) -> Option<(String, String)> {
        for i in rel {
            for j in rel {
                if i.source == j.source && i.target != j.target && i.dx == j.dx && i.dy == j.dy {
                    return Some((i.target.clone(), j.target.clone()));
                } else if i.source != j.source && i.target == j.target && i.dx == j.dx && i.dy == j.dy {
                    return Some((i.source.clone(), j.source.clone()));
                }
            }
        }
        None
    }

    fn swap_name(points: &mut Vec<Point>, btw: &mut Vec<Between>, rel: &mut Vec<Relative>, old: &str, new: &str) {
        for point in points {
            if point.name == old {
                point.name = new.to_string();
            }
        }
        for between in btw {
            if between.a == old {
                between.a = new.to_string();
            }
            if between.b == old {
                between.b = new.to_string();
            }
            if between.mid == old {
                between.mid = new.to_string();
            }
        }
        for r in rel {
            if r.source == old {
                r.source = new.to_string();
            }
            if r.target == old {
                r.target = new.to_string();
            }
        }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [1_018_513_797, 0, 1_004_411_358, 0]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/07_t1.txt")).p1(), ANSWERS[0]); }
    #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/07_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/07.txt")).p1(), ANSWERS[2]); }
    // #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/07.txt")).p2(), ANSWERS[3]); }

    fn check_collapse_between(known: &[(&str, i32, i32)], missing: (&str, i32, i32)) {
        let mut points: Vec<_> = known.iter().map(|&(name, x, y)| Point { name: name.to_string(), x, y }).collect();
        let mut between = vec![Between { mid: "M".to_string(), a: "A".to_string(), b: "B".to_string() }];

        assert!(Problem::collapse_between(&mut points, &mut between));
        assert_eq!(Problem::get_point_location(&points, missing.0), Some((missing.1, missing.2)));
        assert_eq!(points.len(), 3);
        assert!(between.is_empty());
        assert!(!Problem::collapse_between(&mut points, &mut between));
    }

    #[test] fn collapse_between_finds_b() {
        check_collapse_between(&[("M", 4, 2), ("A", 0, 8)], ("B", 8, -4));
    }
    #[test] fn collapse_between_finds_a() {
        check_collapse_between(&[("M", 4, 2), ("B", 8, -4)], ("A", 0, 8));
    }
    #[test] fn collapse_between_finds_midpoint() {
        check_collapse_between(&[("A", 0, 8), ("B", 8, -4)], ("M", 4, 2));
    }
    #[test] fn collapse_between_waits_for_two_points() {
        let mut points = vec![Point { name: "A".to_string(), x: 0, y: 8 }];
        let mut between = vec![Between { mid: "M".to_string(), a: "A".to_string(), b: "B".to_string() }];
        assert!(!Problem::collapse_between(&mut points, &mut between));
        assert_eq!(points.len(), 1);
        assert_eq!(between.len(), 1);
    }

    #[test] fn dedup_points() {
        let mut points = vec![
            Point { name: "A".to_string(), x: 1, y: 2 },
            Point { name: "B".to_string(), x: 3, y: 4 },
            Point { name: "A".to_string(), x: 1, y: 2 },
        ];
        points.sort_unstable();
        points.dedup();
        assert_eq!(points.len(), 2);
    }
    #[allow(clippy::useless_vec)]
    #[test] fn sort_points() {
        let mut points = vec![
            Point { name: "B".to_string(), x: 0, y: 0 },
            Point { name: "A".to_string(), x: 1, y: 2 },
            Point { name: "A".to_string(), x: 0, y: 3 },
            Point { name: "A".to_string(), x: 1, y: 1 },
        ];
        points.sort_unstable();
        let ordered: Vec<_> = points.iter().map(|p| (p.name.as_str(), p.x, p.y)).collect();
        assert_eq!(ordered, [("A", 0, 3), ("A", 1, 1), ("A", 1, 2), ("B", 0, 0)]);
    }
}
