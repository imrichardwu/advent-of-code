use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let barcode: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();

    let mut res = 0;
    for pattern in 1..=barcode.len() {
        let mut slot = HashMap::new();
        let mut ok = true;

        for (i, &c) in barcode.iter().enumerate() {
            if c == '?' {
                continue;
            }

            let existing = *slot.entry(i % pattern).or_insert(c);
            if existing != c {
                ok = false;
                break;
            }
        }
        if ok {
            res += pattern;
            break;
        }
    }

    println!("{}", res)
}
