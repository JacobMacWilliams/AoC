use std::collections::HashMap;
use std::fs;
fn main() {
    let contents = fs::read_to_string("input.txt").expect("File not found.");
    let numbers = contents.split("\r\n");
    let mut counts: HashMap<u32, _> = HashMap::new();
    for element in numbers {
        let num = match element.parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }
    let mut hash_vec: Vec<(&u32, &u32)> = counts.iter().collect();
    hash_vec.sort_by(|a, b| b.1.cmp(a.1));
    let ans_1 = hash_vec[0].0 * hash_vec[1].0 * hash_vec[2].0;
    let last_idx = hash_vec.len() - 1;
    let ans_2 = hash_vec[last_idx].0 * hash_vec[last_idx - 1].0 * hash_vec[last_idx - 2].0;
    println!("{}", ans_1);
    println!("{}", ans_2);
}
