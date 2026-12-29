// SOLUTION:
// 1 initial node is a corner node
// 2 traverse to the next node with the smallest number of connections
// 3 once we are safely on the next node all references to the previous one can be removed, we will never visit it again.
// 5 repeat steps 2 and 3 until all edges have been consumed and this iteration terminates. This should be the center given odd dimensions.

use graph::Graph;
use matrix::Matrix;

pub mod graph;
pub mod matrix;

const GRID_SIZE: usize = 1681;
const GRID_XY: usize = 41;

fn main() {
    let mut graph = Graph::from_file("input.txt");
    let mut grid: Matrix<i32, GRID_SIZE> = Matrix::new(GRID_XY, GRID_XY);
    let spiral_matrix_iterator = get_spiral_iterator();
    for (node_id, (row, col)) in graph.spiral_iter().zip(spiral_matrix_iterator) {
        grid.set(row, col, node_id);
    }
    println!("{}", *grid.get(20, 20).unwrap())
}

fn get_spiral_iterator() -> Vec<(usize, usize)> {
    let mut result = Vec::with_capacity(GRID_SIZE);

    for layer in 0..(GRID_XY + 1) / 2 {
        let start = layer;
        let end = GRID_XY - 1 - layer;

        // Top edge: left to right
        for col in start..=end {
            result.push((start, col));
        }

        // Right edge: top to bottom
        for row in (start + 1)..=end {
            result.push((row, end));
        }

        // Bottom edge: right to left
        if start < end {
            for col in (start..end).rev() {
                result.push((end, col));
            }

            // Left edge: bottom to top
            for row in ((start + 1)..end).rev() {
                result.push((row, start));
            }
        }
    }

    result
}

// fn get_snake_iterator() -> Vec<(usize, usize)> {
//     let (mut row, mut col): (usize, usize) = (0, 0);
//     let mut snake_iter: Vec<(usize, usize)> = vec![];
//     let mut increasing = true;
//
//     while col < GRID_XY {
//         while (0 <= row) && (row < GRID_XY) {
//             snake_iter.push((row, col));
//             if increasing {
//                 row += 1;
//             } else {
//                 row -= 1;
//             }
//         }
//         increasing = !increasing;
//         col += 1;
//     }
//     snake_iter
// }

// fn get_corners(graph: Graph) -> [i32; 4] {
//     let mut corners = [-1; 4];
// }
