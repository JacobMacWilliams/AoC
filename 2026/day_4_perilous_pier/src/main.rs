//QUESTIONS FOR LATER REVIEW:
// 1. Why do so many iterators return their own types.
//
// Relationship between a slice and heap allocated object:
// 3. Why are string literals slices?
// 4. Why can both Strings and Vec<T> be considered slices.
// 5. Why are 3 and 4 true but Strings are not string literals.
// 6. What is a Fat Pointer and why does that mean that arrays
// can't produce slices that support a step argument?
use std::fs;

fn main() {
    let mut contents = fs::read_to_string("input.txt").expect("Input should be present.");
    let mut count = 0;
    for line in contents.lines() {
        count += process_string(line);
    }
    println!("{count}");

    contents.retain(|c| !c.is_whitespace());
    count = process_string(&contents);
    println!("{count}");
}

fn process_string(msg: &str) -> i32 {
    let size = msg.len();
    if size == 0 {
        return 0;
    }
    for chunk_size in 1..=size {
        let chunkable = is_chunkable(msg, chunk_size as i32);
        if chunkable {
            return chunk_size as i32;
        }
    }
    panic!("No suitable chunk was found.")
}

fn is_chunkable(msg: &str, size: i32) -> bool {
    if size > (msg.len() as i32) {
        return false;
    }

    for offset in 0..size {
        let mut unique_chars: Vec<char> = vec![];
        for ch in msg.chars().skip(offset as usize).step_by(size as usize) {
            if unique_chars.contains(&ch) || ch == '?' {
                continue;
            } else {
                unique_chars.push(ch);
            }
        }
        if unique_chars.len() > 1 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_msg_processor() {
        let example_1 = "b??";
        let example_2 = "?ro?o?";
        let example_3 = "?????";
        let example_4 = "o??v???y";
        assert_eq!(process_string(example_1), 1);
        assert_eq!(process_string(example_2), 2);
        assert_eq!(process_string(example_3), 1);
        assert_eq!(process_string(example_4), 5);
    }
}
