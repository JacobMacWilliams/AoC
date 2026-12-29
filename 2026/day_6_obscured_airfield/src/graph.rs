use std::collections::hash_map::{Iter, Keys};
use std::collections::{HashMap, HashSet};
use std::fs;

/// Records whether a node is adjacent to an already visited node and, if so,
/// the step at which a neighbour was most recently visited.
///
/// The derived ordering is `Unmarked < Marked(1) < Marked(2) < ...`, so taking
/// the minimum prefers the node whose neighbourhood was visited least recently.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdjacencyMarker {
    #[default]
    Unmarked,
    Marked(usize),
}

#[derive(Default)]
pub struct Node {
    edges: HashSet<i32>,
    marker: AdjacencyMarker,
}

pub struct Graph {
    data: HashMap<i32, Node>,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            data: HashMap::new(),
        }
    }

    // Since insert is always symmetric k being present as a key
    // is equivalent to it being present in a value.
    pub fn contains(&self, k: i32) -> bool {
        self.data.contains_key(&k)
    }

    pub fn get(&self, k: i32) -> Option<&HashSet<i32>> {
        self.data.get(&k).map(|node| &node.edges)
    }

    pub fn get_marker(&self, k: i32) -> Option<AdjacencyMarker> {
        self.data.get(&k).map(|node| node.marker)
    }

    pub fn mark(&mut self, k: i32, step: usize) {
        if let Some(node) = self.data.get_mut(&k) {
            node.marker = AdjacencyMarker::Marked(step);
        }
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

    pub fn keys(&self) -> Keys<'_, i32, Node> {
        self.data.keys()
    }

    pub fn iter(&self) -> Iter<'_, i32, Node> {
        self.data.iter()
    }

    pub fn spiral_iter(&mut self) -> SpiralIter<'_> {
        let corner_id = self.get_corner();

        SpiralIter {
            graph: self,
            node_id: corner_id,
            step: 0,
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
            Some(node) => node.edges.remove(&v),
            None => false,
        }
    }
    // convenience method
    // replicates the hashset interface
    fn insert(&mut self, k: i32, v: i32) -> bool {
        self.data.entry(k).or_default().edges.insert(v)
    }

    fn get_corner(&self) -> Option<i32> {
        // smallest id so the starting corner does not depend on hash order
        self.keys()
            .filter(|id| self.get_degree(**id) == Some(2))
            .min()
            .copied()
    }
}

pub struct SpiralIter<'a> {
    graph: &'a mut Graph,
    node_id: Option<i32>,
    step: usize,
}
impl SpiralIter<'_> {
    fn advance(&mut self, edges: &HashSet<i32>) {
        self.step += 1;

        // Degree alone ties on the step after each corner: the node beside us
        // in the next ring has lost a connection to the side we just walked.
        // That node was marked most recently, so the marker breaks the tie.
        // The id is a last resort (e.g. the very first step) to stay
        // independent of hash order.
        //
        // This must be chosen before the current node marks its neighbours,
        // otherwise every candidate would carry the same marker.
        let next_id = edges
            .iter()
            .min_by_key(|id| {
                (
                    self.graph.get_degree(**id).unwrap_or(usize::MAX),
                    self.graph.get_marker(**id).unwrap_or_default(),
                    **id,
                )
            })
            .copied();

        let current_id = self.node_id.unwrap();

        for id in edges {
            self.graph.symmetric_remove(current_id, *id);
            self.graph.mark(*id, self.step);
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

    #[test]
    fn test_marker_ordering() {
        assert!(AdjacencyMarker::Unmarked < AdjacencyMarker::Marked(0));
        assert!(AdjacencyMarker::Marked(1) < AdjacencyMarker::Marked(2));
    }

    // Builds a size x size grid graph with ids row * size + col.
    fn grid_graph(size: i32) -> Graph {
        let mut graph = Graph::new();
        for row in 0..size {
            for col in 0..size {
                let id = row * size + col;
                if col + 1 < size {
                    graph.symmetric_insert(id, id + 1);
                }
                if row + 1 < size {
                    graph.symmetric_insert(id, id + size);
                }
            }
        }
        graph
    }

    #[test]
    fn test_spiral_iterator_ends_in_center() {
        for size in [3, 5, 7, 41] {
            let mut graph = grid_graph(size);
            let order: Vec<i32> = graph.spiral_iter().collect();
            assert_eq!(order.len(), (size * size) as usize);
            let center = (size / 2) * size + size / 2;
            assert_eq!(*order.last().unwrap(), center);
        }
    }
}
