use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let matrix: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let rows = matrix.len() as i32;
    let cols = matrix[0].len() as i32;

    // bounds-checked lookup; signed ints because rotated corners can fall off the map
    let tree = |r: i32, c: i32| -> bool {
        r >= 0 && r < rows && c >= 0 && c < cols && matrix[r as usize][c as usize] == '#'
    };

    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if !tree(r, c) {
                continue;
            }
            // edge vector v = (dr, dc), dc >= 1 and dr >= 0
            for dc in 1..cols {
                for dr in 0..rows {
                    // the other corners are p+v, p+v+rot(v) and p+rot(v), with rot(dr, dc) = (dc, -dr)
                    if tree(r + dr, c + dc)
                        && tree(r + dr + dc, c + dc - dr)
                        && tree(r + dc, c - dr)
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{}", count);
}
