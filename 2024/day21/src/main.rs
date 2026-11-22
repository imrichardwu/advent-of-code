use std::collections::{HashMap, VecDeque};
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Keypad {
    Numeric,
    Directional,
}

fn position(keypad: Keypad, button: char) -> (i32, i32) {
    match keypad {
        Keypad::Numeric => match button {
            '7' => (0, 0),
            '8' => (0, 1),
            '9' => (0, 2),
            '4' => (1, 0),
            '5' => (1, 1),
            '6' => (1, 2),
            '1' => (2, 0),
            '2' => (2, 1),
            '3' => (2, 2),
            '0' => (3, 1),
            'A' => (3, 2),
            _ => panic!("Invalid numeric button"),
        },

        Keypad::Directional => match button {
            '^' => (0, 1),
            'A' => (0, 2),
            '<' => (1, 0),
            'v' => (1, 1),
            '>' => (1, 2),
            _ => panic!("Invalid directional button"),
        },
    }
}

fn valid(keypad: Keypad, row: i32, col: i32) -> bool {
    match keypad {
        Keypad::Numeric => row >= 0 && row < 4 && col >= 0 && col < 3 && (row, col) != (3, 0),

        Keypad::Directional => row >= 0 && row < 2 && col >= 0 && col < 3 && (row, col) != (0, 0),
    }
}

// Find every shortest valid path between two buttons.
fn shortest_paths(keypad: Keypad, start: char, end: char) -> Vec<String> {
    let source = position(keypad, start);
    let target = position(keypad, end);

    let directions = [(1, 0, 'v'), (-1, 0, '^'), (0, 1, '>'), (0, -1, '<')];

    let mut queue = VecDeque::new();
    queue.push_back((source, String::new()));

    let mut distance = HashMap::new();
    distance.insert(source, 0_usize);

    let mut result = Vec::new();
    let mut shortest = None;

    while let Some(((row, col), path)) = queue.pop_front() {
        if let Some(best) = shortest {
            if path.len() > best {
                break;
            }
        }

        if (row, col) == target {
            shortest = Some(path.len());
            result.push(format!("{}A", path));
            continue;
        }

        for (dr, dc, button) in directions {
            let nr = row + dr;
            let nc = col + dc;
            let next = (nr, nc);
            let next_dist = path.len() + 1;

            if !valid(keypad, nr, nc) {
                continue;
            }

            if next_dist > *distance.get(&next).unwrap_or(&usize::MAX) {
                continue;
            }

            distance.insert(next, next_dist);

            let mut next_path = path.clone();
            next_path.push(button);

            queue.push_back((next, next_path));
        }
    }

    result
}

type Memo = HashMap<(Keypad, char, char, usize), u64>;

// Minimum number of human presses for one transition.
fn cost(keypad: Keypad, start: char, end: char, depth: usize, memo: &mut Memo) -> u64 {
    let key = (keypad, start, end, depth);

    if let Some(&answer) = memo.get(&key) {
        return answer;
    }

    let paths = shortest_paths(keypad, start, end);

    if depth == 0 {
        let answer = paths[0].len() as u64;
        memo.insert(key, answer);
        return answer;
    }

    let mut best = u64::MAX;

    for path in paths {
        let mut total = 0;
        let mut prev = 'A';

        for button in path.chars() {
            total += cost(Keypad::Directional, prev, button, depth - 1, memo);

            prev = button;
        }

        best = best.min(total);
    }

    memo.insert(key, best);

    best
}

// Calculate the sum of complexities.
fn solve(codes: &[&str], robots: usize, memo: &mut Memo) -> u64 {
    let mut answer = 0;

    for &code in codes {
        let mut presses = 0;
        let mut prev = 'A';

        for button in code.chars() {
            presses += cost(Keypad::Numeric, prev, button, robots, memo);

            prev = button;
        }

        let numeric: u64 = code.trim_end_matches('A').parse().unwrap();

        let complexity = presses * numeric;

        answer += complexity;
    }

    answer
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input.txt");

    let codes: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    let mut memo = HashMap::new();

    let part1 = solve(&codes, 2, &mut memo);
    println!("Part 1: {}", part1);

    let part2 = solve(&codes, 25, &mut memo);
    println!("Part 2: {}", part2);
}
