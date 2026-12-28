// SOLUTION:
// 1 initial node is a corner node
// 2 the rest of the row is characterized by all perimeter nodes with one connection to all previously visited nodes
// 3 once a node has been visited and assigned to the grid we will never visit it again, so it can be popped from
// the edges of the next node we travel too. In other words we should burn all bridges once crossing them.
// 4 termination of the row is indicated by the corner node.
// 5 Since we were burning our bridges the edges vec now defines a new grid with one fewer row.
// 6 The new corner of this new grid is the unvisited node connected to the terminating corner of the last row.
// 7 Repeat until all edges have been consumed.
use graph::{build_graph, find_corners};
use matrix::Matrix;
use std::fs;
const INPUT_LENGTH: usize = 1570;

pub mod graph;
pub mod matrix;

fn main() {
    let contents = fs::read_to_string("input.txt").unwrap();
    let lines: Vec<&str> = contents.lines().collect();

    let grid: Matrix<i32, 1521> = Matrix::new(39, 39);
    let mut nodes: [i32; INPUT_LENGTH] = [-1; INPUT_LENGTH];
    let mut edges: [[Option<usize>; 4]; INPUT_LENGTH] = [[None; 4]; INPUT_LENGTH]; // testing limits of allocating only on stack
    build_graph(lines, &mut nodes, &mut edges);
    let corner_idxs = find_corners(&edges);
}
