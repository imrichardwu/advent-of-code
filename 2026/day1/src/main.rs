use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let nums: Vec<i64> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut counter: HashMap<i64, i32> = HashMap::new();

    for &num in &nums {
        *counter.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, i32)> = counter.into_iter().collect();

    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let res: i64 = entries.iter().take(3).map(|&(id, _)| id).product();

    println!("{}", res);
}
