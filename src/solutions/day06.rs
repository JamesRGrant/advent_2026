use crate::Solve;
use petgraph::dot::{Config, Dot};
use petgraph::graph::{NodeIndex, UnGraph};
// use petgraph::visit::Bfs;
use std::collections::{HashMap, HashSet};
use std::fs;

pub struct Problem {
    graph: UnGraph<u32, ()>,
    node_indices: HashMap<u32, NodeIndex>,
}
impl Solve for Problem {
    /// Find the middle of an orthogonal grid
    fn p1(&mut self) -> i64 {
        let mut remaining = self.node_indices.clone();

        // Start by finding all the borders (only 2 or 3 neighbors)
        let mut to_remove = HashSet::new();
        for idx in self.graph.node_indices() {
            // let node_name = &self.graph[idx];
            if self.graph.neighbors(idx).count() < 4 {
                remaining.remove(&self.graph[idx]);
                for neighbor_idx in self.graph.neighbors(idx) {
                    to_remove.insert(neighbor_idx);
                }
            }
        }

        // OK, now find the neighbors, remove them, then repeat
        while remaining.len() > 1 {
            let mut next_remove = HashSet::new();
            for &idx in &to_remove {
                remaining.remove(&self.graph[idx]);
                for neighbor_idx in self.graph.neighbors(idx) {
                    next_remove.insert(neighbor_idx);
                }
            }
            // to_remove.clesar();
            to_remove = next_remove;
        }

        // Get the value of the remaining node
        let remaining_node_value = *remaining.keys().next().unwrap();
        remaining_node_value as i64
        // let dot_output = format!("{:?}", Dot::with_config(&self.graph, &[Config::EdgeNoLabel]));
        // println!("{}", dot_output);
        // self.graph.node_count() as i64
    }

    /// Short Description
    fn p2(&mut self) -> i64 {
        let dot_output = format!("{:?}", Dot::with_config(&self.graph, &[Config::EdgeNoLabel]));
        fs::write("graph.dot", &dot_output).expect("Unable to write DOT file");

        // println!("{}", dot_output);
        0
    }
}
impl Problem {
    pub fn new(data: &[String]) -> Self {
        let mut graph = UnGraph::<u32, ()>::new_undirected();
        let mut node_indices: HashMap<u32, NodeIndex> = HashMap::new();

        // Helper closure to get an existing node or insert a new one at runtime
        let mut get_or_insert_node = |g: &mut UnGraph<u32, ()>, name: u32| -> NodeIndex {
            *node_indices.entry(name).or_insert_with(|| g.add_node(name))
        };
        for line in data {
            let parts: Vec<&str> = line.split('-').collect();
            let targets: Vec<u32> = parts[1].split(',').map(|s| s.trim().parse().unwrap()).collect();
            let source: u32 = parts[0].trim().parse().unwrap();
            let source_index = get_or_insert_node(&mut graph, source);
            for &target in &targets {
                let target_index = get_or_insert_node(&mut graph, target);
                graph.add_edge(source_index, target_index, ());
            }
        }

        Problem { graph, node_indices }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod test {
    use super::*;
    use crate::load_file;
    const ANSWERS: [i64; 4] = [6, 0, 1079, 0]; // [test_p1, test_p2, real_p1, real_p2]

    #[test] fn t1() { assert_eq!(Problem::new(&load_file("input/06_t1.txt")).p1(), ANSWERS[0]); }
//     #[test] fn t2() { assert_eq!(Problem::new(&load_file("input/06_t2.txt")).p2(), ANSWERS[1]); }
    #[test] fn p1() { assert_eq!(Problem::new(&load_file("input/06.txt")).p1(), ANSWERS[2]); }
//     #[test] fn p2() { assert_eq!(Problem::new(&load_file("input/06.txt")).p2(), ANSWERS[3]); }
}
