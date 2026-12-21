use std::collections::HashMap;
use std::fs;
fn main() {
    let contents = fs::read_to_string("input.txt").expect("File not found.");
    let char_idx_map: HashMap<char, u32> = "roygbv"
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as u32))
        .collect();
    // println!("{:?}", char_idx_map);
    let program: Vec<char> = contents.trim().chars().collect();
    let mut pos_idx: u32 = 0;
    let mut distance: u32 = 0;
    for dest in &program {
        let dest_idx: &u32 = char_idx_map.get(dest).expect("Found idx.");
        let n = char_idx_map.len() as u32;
        let increment = (dest_idx + n - pos_idx - 1) % n + 1;
        // println!("{}, {}, {}", pos_idx, dest_idx, increment);
        pos_idx = *dest_idx;
        distance = distance + increment
    }
    println!("{}", distance);
}
