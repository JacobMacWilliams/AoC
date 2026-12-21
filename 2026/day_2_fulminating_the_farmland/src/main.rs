use std::collections::HashMap;
use std::fs;
fn main() {
    let char_idx_map: HashMap<char, u32> = "roygbv"
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as u32))
        .collect();

    let n = char_idx_map.len() as u32;

    // Mapping in the coming loop is more efficient, but this is
    // much easier to follow.
    let char_program: Vec<char> = fs::read_to_string("input.txt")
        .expect("The file input.txt should be present.")
        .trim()
        .chars()
        .collect();

    let int_program: Vec<u32> = char_program
        .iter()
        .map(|c| {
            char_idx_map
                .get(&c)
                .copied()
                .expect("All chars should be present in the string 'roygbv'.")
        })
        .collect();
    // println!("{:?}", char_idx_map);
    let mut pos: u32 = 0;
    let mut distance: u32 = 0;
    for dest in &int_program {
        let increment = (dest + n - pos - 1) % n + 1; // dest + n prevents overflow due to negatives.
        // println!("{}, {}, {}", pos_idx, dest_idx, increment);
        pos = *dest;
        distance = distance + increment
    }
    println!("{}", distance);
}
