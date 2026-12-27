const BUTTONS: [&str; 10] = [
    "[noinput]",
    "[1->9]",
    "[*6]",
    "[6]",
    "[*9]",
    "[oct]",
    "[3]",
    "[bksp]",
    "[0->9]",
    "[/2]",
];

// 1 press:
//"[6]","[3]","[0->9]" [0,6,3,9]
// 2 press:
//"[6]","[3]","[*6]","[*9]","[/2]" [0,6,3,9,66,33,96,93,36,18,54,27,81,3,1,4]

fn main() {
    let mut values: Vec<u32> = vec![0];
    loop {
        let mut new_vals: Vec<u32> = vec![];
        for input in &values {
            for button in BUTTONS {
                let output = press_button(button, *input);
                if !values.contains(&output) && !new_vals.contains(&output) {
                    new_vals.push(output)
                }
            }
        }
        let new_filtered_vals: Vec<&u32> = new_vals
            .iter()
            .filter(|n| n.to_string().len() < 5)
            .collect();
        if new_filtered_vals.len() == 0 {
            break;
        }
        values.extend(new_filtered_vals);
        values.sort();
    }
    let total: u32 = values.iter().sum::<u32>();
    println!("{}", total);
}

fn press_button(button: &str, input: u32) -> u32 {
    let output = match button {
        "[noinput]" => input,
        "[1->9]" => map_nums(1, 9, input),
        "[*6]" => input * 6,
        "[6]" => append_num(6, input),
        "[*9]" => input * 9,
        "[oct]" => get_oct_representation(input),
        "[3]" => append_num(3, input),
        "[bksp]" => input / 10,
        "[0->9]" => map_nums(0, 9, input),
        "[/2]" => input / 2,
        _ => panic!("fuck."),
    };
    output
}

fn map_nums(from: u32, to: u32, num: u32) -> u32 {
    let chars: Vec<char> = num.to_string().chars().collect();
    let output_str: String = chars
        .iter()
        .map(|c| {
            if *c == char::from_digit(from, 10).unwrap() {
                char::from_digit(to, 10).unwrap()
            } else {
                *c
            }
        })
        .collect();
    output_str.parse().unwrap()
}

fn append_num(num: u32, input: u32) -> u32 {
    if input == 0 {
        return num;
    }
    let mut chars: Vec<char> = input.to_string().chars().collect();
    chars.push(char::from_digit(num, 10).unwrap());
    let output_str: String = chars.iter().collect();
    output_str.parse().unwrap()
}

fn get_oct_representation(num: u32) -> u32 {
    if num == 0 {
        return 0;
    }
    let mut result: u32 = num;
    let mut coefficients: Vec<u32> = vec![];
    while result > 0u32 {
        let coefficient = result % (8u32);
        coefficients.push(coefficient);
        result /= 8u32;
    }
    let output_str: String = coefficients
        .iter()
        .map(|n| char::from_digit(*n, 10).unwrap())
        .rev()
        .collect();
    output_str.parse().unwrap()
}

// To survive the scope of this function we need to make sure that the closures own their variables
// by value hence the move statements.
// b needs to be cloneable since map consumes b (map(self) transfers ownership to map).
// If b was not cloneable b would be freed after iterating through the first element of a.
// a's items need to be clonable so that the inner closure can take ownership.
fn cartesian_product<T, B>(a: impl Iterator<Item = T>, b: B) -> impl Iterator<Item = (T, T)>
where
    T: Clone,
    B: Iterator<Item = T> + Clone,
{
    a.flat_map(move |x| b.clone().map(move |y| (x.clone(), y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_one_to_nine() {
        let input_1 = 1;
        let input_2 = 0;
        let input_3 = 111;
        let input_4 = 90231;
        assert_eq!(map_nums(1, 9, input_1), 9);
        assert_eq!(map_nums(1, 9, input_2), 0);
        assert_eq!(map_nums(1, 9, input_3), 999);
        assert_eq!(map_nums(1, 9, input_4), 90239);
    }

    #[test]
    fn test_append_6() {
        let input_1 = 0;
        let input_2 = 6;
        let input_3 = 45;
        assert_eq!(append_num(6, input_1), 6);
        assert_eq!(append_num(6, input_2), 66);
        assert_eq!(append_num(6, input_3), 456);
    }

    #[test]
    fn test_get_oct_representation() {
        let input_1 = 0;
        let input_2 = 123;
        let input_3 = 173;
        assert_eq!(get_oct_representation(input_1), 0);
        assert_eq!(get_oct_representation(input_2), 173);
        assert_eq!(get_oct_representation(input_3), 255);
    }

    #[test]
    fn test_cartesian_product() {
        let input_1 = 0..2;
        let input_2 = 0..2;
        let product: Vec<(i32, i32)> = cartesian_product(input_1, input_2).collect();
        assert_eq!(product, [(0, 0), (0, 1), (1, 0), (1, 1)]);
    }
}
