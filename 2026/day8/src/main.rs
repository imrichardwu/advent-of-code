use std::fs;

fn password(seed: &str, start: usize, length: usize) -> String {
    let l = start - 1; // window is [l, r)
    let r = l + length;

    // n = number of steps until the string covers r
    let mut n = 0;
    let mut sz = seed.len();
    while sz < r {
        n += 1;
        sz += n;
    }

    // step i only reads s[i-1..2i-1], so only the first 2n letters matter
    let cap = (2 * n).max(seed.len());
    let mut s: Vec<u8> = seed.bytes().collect();
    let mut res = vec![b'?'; length];
    let mut sz = seed.len(); // size of the full string, stored or not

    for i in 1..=n {
        // chunk[j] = s[2i-2-j] lands at position sz + j
        if sz + i > l && sz < r {
            for j in l.max(sz) - sz..r.min(sz + i) - sz {
                res[sz + j - l] = s[2 * i - 2 - j];
            }
        }
        if s.len() < cap {
            let chunk: Vec<u8> = s[i - 1..2 * i - 1]
                .iter()
                .rev()
                .take(cap - s.len())
                .copied()
                .collect();
            s.extend(chunk);
        }
        sz += i;
    }

    // window may start inside the seed
    for j in 0..length {
        if l + j < seed.len() {
            res[j] = seed.as_bytes()[l + j];
        }
    }

    String::from_utf8(res).unwrap()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let seed = input
        .lines()
        .find_map(|line| line.strip_prefix("Seed:"))
        .expect("missing 'Seed:' line")
        .trim();
    let password_start = input
        .lines()
        .find_map(|line| line.strip_prefix("Password start:"))
        .expect("missing 'Password start:' line")
        .trim()
        .parse::<usize>()
        .expect("password start is not a valid number")
        + 100000000000000;
    let password_length = input
        .lines()
        .find_map(|line| line.strip_prefix("Password length:"))
        .expect("missing 'Password length:' line")
        .trim()
        .parse()
        .expect("password length is not a valid number");

    let res = password(seed, password_start, password_length);
    println!("{}", res);
}
