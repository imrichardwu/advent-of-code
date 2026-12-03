use std::{collections::HashMap, fs};

// fn main() {
//     let input = fs::read_to_string("input.txt").expect("failed to read file");
//     let colors = "roygbv";

//     let mut pos = 0; // starts on red
//     let mut total = 0;

//     for c in input.trim().chars() {
//         let target = colors.find(c).expect("unknown color");

//         // add 6 before subtracting so the usize never underflows
//         let dist = (target + 6 - pos) % 6;

//         if dist == 0 {
//             total += 6;
//         } else {
//             total += dist;
//         }

//         pos = target;
//     }

//     println!("{}", total);
// }

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");
    let colors = "roygbv";

    let mut pos = 0;
    let mut total = 0;

    let mut counts: HashMap<usize, i32> = HashMap::new();
    for c in input.trim().chars() {
        let idx = colors.find(c).expect("unknown color");
        *counts.entry(idx).or_insert(0) += 1;
    }

    for _ in 0..input.trim().len() {
        let mut best_dist = 0;
        let mut best_target = 0;

        for target in 0..6 {
            if counts.get(&target).copied().unwrap_or(0) == 0 {
                continue;
            }

            let mut dist = (target + 6 - pos) % 6;
            if dist == 0 {
                dist = 6;
            }
            if dist > best_dist {
                best_dist = dist;
                best_target = target;
            }
        }

        *counts.get_mut(&best_target).unwrap() -= 1;
        total += best_dist;
        pos = best_target;
    }

    println!("{}", total);
}
