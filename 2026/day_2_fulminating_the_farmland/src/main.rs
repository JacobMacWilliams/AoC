use std::fs;
// Using an array instead of a hash map to avoid heap allocation.
const CHAR_IDX_MAP: [(char, u8); 6] = [
    ('r', 0u8),
    ('o', 1u8),
    ('y', 2u8),
    ('g', 3u8),
    ('b', 4u8),
    ('v', 5u8),
];

const N: u8 = CHAR_IDX_MAP.len() as u8;

fn main() {
    // Mapping in the for loop is more efficient, but this is
    // easier to follow.
    let char_program: Vec<char> = fs::read_to_string("input.txt")
        .expect("The file input.txt should be present.")
        .trim()
        .chars()
        .collect();

    let int_program: Vec<u8> = char_program
        .iter()
        .map(|c1| get(c1).unwrap())
        .copied()
        .collect();

    let distance = get_total_distance(&int_program);
    println!("{}", distance);
}

// Mirroring the get interface of a HashMap.
fn get(c: &char) -> Option<&u8> {
    for (c_w, i) in CHAR_IDX_MAP.iter() {
        if c == c_w {
            return Some(&i);
        }
    }
    None
}

fn get_total_distance(program: &Vec<u8>) -> u32 {
    let mut pos: u8 = 0;
    let mut distance: u32 = 0;
    for dest in program {
        let delta = metric(pos, *dest);
        // println!("{}, {}, {}", pos_idx, dest_idx, increment);
        pos = *dest;
        distance = distance + delta as u32
    }
    distance
}

fn metric(x: u8, y: u8) -> u8 {
    (y + N - x - 1) % N + 1 // dest + n prevents overflow due to negatives.
}
