pub fn find_corners(edges: &[[Option<usize>; 4]]) -> [Option<usize>; 4] {
    let mut idxs: [Option<usize>; 4] = [None; 4];
    let mut count = 0;
    for (i, edge) in edges.iter().enumerate() {
        let none_count: i32 = edge.iter().map(|n| if *n == None { 1 } else { 0 }).sum();
        if none_count == 2 {
            idxs[count] = Some(i);
            count += 1;
        }
    }
    idxs
}

pub fn build_graph(lines: Vec<&str>, nodes: &mut [i32], edges: &mut [[Option<usize>; 4]]) {
    for (i, line) in lines.iter().enumerate() {
        let (node, edges_str) = line
            .split_once('-')
            .expect("Each line should contain a '-' separator.");

        let nodes_tmp: i32 = node
            .parse()
            .expect("Each line should contain an integer in the first position.");

        let mut edges_tmp: [Option<usize>; 4] = [None; 4];

        for (j, num) in edges_str.split(',').enumerate() {
            assert!(j < 4, "A node cannot have more than 4 edges");
            edges_tmp[j] = Some(num.parse().unwrap());
        }

        nodes[i] = nodes_tmp;
        edges[i] = edges_tmp;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_corners() {
        let corner: [Option<usize>; 4] = [Some(0), Some(1), None, None];
        let corners: [[Option<usize>; 4]; 2] = [corner, corner.clone()];
        let idxs = find_corners(&corners);
        assert_eq!(idxs, [Some(0 as usize), Some(1 as usize), None, None]);

        let perimeter: [Option<usize>; 4] = [Some(0), Some(1), Some(2), None];
        let edges: [[Option<usize>; 4]; 3] = [corner, corner.clone(), perimeter];
        let idxs = find_corners(&edges);
        assert_eq!(idxs, [Some(0 as usize), Some(1 as usize), None, None]);
    }
}
