use std::collections::hash_map::{Iter, Keys};
use std::collections::{HashMap, HashSet};
use std::fs;

pub struct Graph {
    data: HashMap<i32, HashSet<i32>>,
}

impl Graph {
    pub fn new() -> Self {
        let map: HashMap<i32, HashSet<i32>> = HashMap::new();
        Graph { data: map }
    }

    // Since insert is always symmetric k being present as a key
    // is equivalent to it being present in a value.
    pub fn contains(&self, k: i32) -> bool {
        self.data.contains_key(&k)
    }

    pub fn get(&self, k: i32) -> Option<&HashSet<i32>> {
        self.data.get(&k)
    }

    pub fn get_degree(&self, k: i32) -> Option<usize> {
        match self.get(k) {
            Some(set) => Some(set.len()),
            None => None,
        }
    }

    // intended as the standard insert method
    // replicates the hashset interface
    pub fn symmetric_remove(&mut self, k: i32, v: i32) -> bool {
        let k_removed_v = self.remove(k, v);
        let v_removed_k = self.remove(v, k);
        k_removed_v || v_removed_k
    }

    // intended as the standard insert method
    // replicates the hashset interface
    pub fn symmetric_insert(&mut self, k: i32, v: i32) -> bool {
        let k_connects_v = self.insert(k, v);
        let v_connects_k = self.insert(v, k);
        k_connects_v || v_connects_k
    }

    pub fn keys(&self) -> Keys<'_, i32, HashSet<i32>> {
        self.data.keys()
    }

    pub fn iter(&self) -> Iter<'_, i32, HashSet<i32>> {
        self.data.iter()
    }

    pub fn spiral_iter(&mut self) -> SpiralIter<'_> {
        let corner_id = self.get_corner();

        SpiralIter {
            graph: self,
            node_id: corner_id,
        }
    }

    pub fn from_file(file: &str) -> Graph {
        let mut graph: Graph = Graph::new();
        let contents = fs::read_to_string(file).unwrap();
        let lines: Vec<&str> = contents.lines().collect();
        for line in lines {
            let (node, edges_str) = line
                .split_once('-')
                .expect("Each line should contain a '-' separator.");

            let mut edges_tmp: Vec<i32> = vec![];

            for node_id in edges_str.split(',') {
                edges_tmp.push(node_id.parse().unwrap());
            }

            let nodes_tmp: i32 = node
                .parse()
                .expect("Each line should contain an integer in the first position.");

            let nodes_tmp: Vec<i32> = vec![nodes_tmp; edges_tmp.len()];

            let connections: Vec<(&i32, &i32)> = nodes_tmp.iter().zip(&edges_tmp).collect();

            for (id_1, id_2) in connections {
                graph.symmetric_insert(*id_1, *id_2);
            }
        }
        graph
    }

    // convenience method
    // replicates the hashset interface
    fn remove(&mut self, k: i32, v: i32) -> bool {
        match self.data.get_mut(&k) {
            Some(set) => set.remove(&v),
            None => false,
        }
    }
    // convenience method
    // replicates the hashset interface
    fn insert(&mut self, k: i32, v: i32) -> bool {
        match self.data.get_mut(&k) {
            Some(set) => set.insert(v),
            None => {
                let mut set = HashSet::new();
                set.insert(v);
                if let Some(_) = self.data.insert(k, set) {
                    return false;
                }
                true
            }
        }
    }

    fn get_corner(&self) -> Option<i32> {
        self.keys()
            .find(|id| self.get_degree(**id) == Some(2))
            .copied()
    }
}

pub struct SpiralIter<'a> {
    graph: &'a mut Graph,
    node_id: Option<i32>,
}
impl SpiralIter<'_> {
    fn advance(&mut self, edges: &HashSet<i32>) {
        let next_id = edges
            .iter()
            .min_by_key(|id| self.graph.get_degree(**id).unwrap_or(usize::MAX))
            .copied();

        let current_id = self.node_id.unwrap();

        for id in edges {
            self.graph.symmetric_remove(current_id, *id);
        }

        self.node_id = next_id;
    }
}

impl Iterator for SpiralIter<'_> {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        let current_id = self.node_id?;

        let edges = self.graph.get(current_id)?.clone();

        self.advance(&edges);

        Some(current_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        let mut graph: Graph = Graph::new();
        let inserted = graph.insert(0, 1);
        assert_eq!(inserted, true);

        let val = graph.get(0).unwrap().get(&1).copied().unwrap_or(-1);
        assert_eq!(val, 1);

        let inserted = graph.symmetric_insert(0, 1);
        assert_eq!(inserted, true);
        let val = graph.get(1).unwrap().get(&0).copied().unwrap_or(-1);
        assert_eq!(val, 0);
    }

    #[test]
    fn test_remove() {
        let mut graph: Graph = Graph::new();
        let inserted = graph.symmetric_insert(0, 1);
        assert_eq!(inserted, true);
        assert_eq!(graph.get(1).unwrap().len(), 1);
        let removed = graph.remove(1, 0);
        assert_eq!(removed, true);
        assert_eq!(graph.get(1).unwrap().len(), 0);
    }

    #[test]
    fn test_from_file() {
        _ = fs::write("input_test.txt", "0-1,2\n1-0,2\n2-0,1\n");
        let graph = Graph::from_file("input_test.txt");
        assert!(graph.contains(0));
        assert!(graph.contains(1));
        assert!(graph.contains(2));
        assert_eq!(*graph.get(0).unwrap(), HashSet::from([1, 2]));
        assert_eq!(*graph.get(1).unwrap(), HashSet::from([0, 2]));
        assert_eq!(*graph.get(2).unwrap(), HashSet::from([1, 0]));
    }

    #[test]
    fn test_spiral_iterator() {
        _ = fs::write("input_test.txt", "0-1,2\n1-0,2\n2-0,1\n");
        let mut graph = Graph::from_file("input_test.txt");
        let mut count = 0;
        for node in graph.spiral_iter() {
            println!("{node}");
            count += 1
        }
        assert_eq!(count, 3);
    }
}
