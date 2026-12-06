use std::{collections::HashSet, fs};

fn press(v: u128, b: &str) -> u128 {
    let s = v.to_string();
    if b == "oct" {
        format!("{v:o}").parse().unwrap()
    } else if b == "bksp" {
        s[..s.len() - 1].parse().unwrap_or(0)
    } else if let Some((a, c)) = b.split_once("->") {
        s.replace(a, c).parse().unwrap()
    } else if let Some(n) = b.strip_prefix('*') {
        v * n.parse::<u128>().unwrap()
    } else if let Some(n) = b.strip_prefix('/') {
        v / n.parse::<u128>().unwrap()
    } else {
        format!("{s}{b}").parse().unwrap()
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|b| b.trim_matches(|c| c == '[' || c == ']'))
        .collect();

    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut queue: Vec<u128> = vec![0];

    while let Some(v) = queue.pop() {
        for b in &buttons {
            let value = press(v, b);
            if value > 9999 {
                continue;
            }
            if seen.insert(value) {
                queue.push(value);
            }
        }
    }

    println!("{}", seen.iter().sum::<u128>());
}
