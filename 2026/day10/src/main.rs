use std::{
    collections::{HashMap, VecDeque},
    fs,
    hash::{BuildHasherDefault, Hasher},
};

const INF: u32 = 1 << 28;
const NONE: u16 = u16::MAX;

// Tiny Fx-style hasher: the std SipHash is slow for lots of small keys
#[derive(Default)]
struct Fx(u64);

impl Hasher for Fx {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

// The grid flattened to one index per cell, with neighbours precomputed
struct Maze {
    n: usize,
    // nxt[d][i] = cell reached from i by moving in direction d (up, down, left, right),
    // or NONE if that is a wall / off the grid
    nxt: [Vec<u16>; 4],
    robots: Vec<u16>,
    shelters: Vec<u16>,
}

impl Maze {
    fn parse(region: &str) -> Maze {
        let grid: Vec<&[u8]> = region.lines().map(|l| l.as_bytes()).collect();
        let rows = grid.len();
        let cols = grid[0].len();
        let n = rows * cols;
        assert!(n < NONE as usize);

        let mut nxt = [vec![NONE; n], vec![NONE; n], vec![NONE; n], vec![NONE; n]];
        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

        for r in 0..rows {
            for c in 0..cols {
                match grid[r][c] {
                    b'#' => continue,
                    b'@' => robots.push((r * cols + c) as u16),
                    b'S' => shelters.push((r * cols + c) as u16),
                    _ => {}
                }

                for (d, (dr, dc)) in directions.iter().enumerate() {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;

                    if nr < 0 || nc < 0 || nr >= rows as isize || nc >= cols as isize {
                        continue;
                    }

                    if grid[nr as usize][nc as usize] != b'#' {
                        nxt[d][r * cols + c] = (nr as usize * cols + nc as usize) as u16;
                    }
                }
            }
        }

        Maze { n, nxt, robots, shelters }
    }

    // Multi-source BFS; the step count rides along in the deque
    fn bfs(&self, sources: &[u16]) -> Vec<u32> {
        let mut dist = vec![INF; self.n];
        let mut queue: VecDeque<(u16, u32)> = VecDeque::new();

        for &s in sources {
            dist[s as usize] = 0;
            queue.push_back((s, 0));
        }

        while let Some((p, steps)) = queue.pop_front() {
            for d in 0..4 {
                let q = self.nxt[d][p as usize];

                if q != NONE && dist[q as usize] == INF {
                    dist[q as usize] = steps + 1;
                    queue.push_back((q, steps + 1));
                }
            }
        }

        dist
    }
}

// Part 1: every robot gets its own shelter, send instructions one robot at a time
fn solution1(m: &Maze) -> u32 {
    let k = m.robots.len();
    let s = m.shelters.len();

    // costs[i][j] = steps for robot i to reach shelter j
    let costs: Vec<Vec<u32>> = m
        .robots
        .iter()
        .map(|&r| {
            let dist = m.bfs(&[r]);
            m.shelters.iter().map(|&sh| dist[sh as usize]).collect()
        })
        .collect();

    // Cheapest assignment (bitmask DP over shelters; robot i is the popcount of mask)
    let mut dp = vec![INF; 1 << s];
    dp[0] = 0;

    for mask in 0..dp.len() {
        let i = mask.count_ones() as usize;
        if dp[mask] >= INF || i >= k {
            continue;
        }
        for j in 0..s {
            if mask & (1 << j) == 0 && costs[i][j] < INF {
                let next = mask | (1 << j);
                dp[next] = dp[next].min(dp[mask] + costs[i][j]);
            }
        }
    }

    (0..dp.len())
        .filter(|&mask| mask.count_ones() as usize == k)
        .map(|mask| dp[mask])
        .min()
        .unwrap()
}

// Part 2: broadcast mode. Every instruction moves all robots at once, so search over
// the positions of all robots together.
//
// A* with the heuristic "farthest any robot is from its nearest shelter": every robot
// needs at least that many moves, and one instruction changes it by at most 1, so it is
// admissible and consistent. That means f never decreases, so a bucket queue indexed by
// f replaces the heap and every state is expanded once.
fn solution2(m: &Maze) -> u32 {
    let k = m.robots.len();
    let dmin = m.bfs(&m.shelters);

    let h = |state: &[u16]| state.iter().map(|&p| dmin[p as usize]).max().unwrap();

    // Robots are interchangeable, so keep positions sorted to dedupe states
    let mut start = m.robots.clone();
    start.sort_unstable();

    let h0 = h(&start);
    assert!(h0 < INF, "a robot can never reach a shelter");

    let mut best: FxMap<Vec<u16>, u32> = FxMap::default();
    let mut buckets: Vec<Vec<(Vec<u16>, u32)>> = vec![Vec::new(); h0 as usize + 1];
    let mut occupied = vec![false; m.n];

    best.insert(start.clone(), 0);
    buckets[h0 as usize].push((start, 0));

    for f in 0.. {
        if f >= buckets.len() {
            break;
        }

        while let Some((state, g)) = buckets[f].pop() {
            if best[&state] < g {
                continue; // reached more cheaply since this entry was queued
            }

            if f as u32 == g {
                return g; // h == 0: every robot is on a shelter
            }

            for d in 0..4 {
                for &p in &state {
                    occupied[p as usize] = true;
                }

                // `state` is sorted by index. Move the robots at the front of the push
                // first, so a robot can step into the spot a robot ahead just left:
                // front-first is ascending for up/left, descending for down/right.
                let mut next = state.clone();
                for ii in 0..k {
                    let i = if d % 2 == 0 { ii } else { k - 1 - ii };
                    let p = state[i];
                    let q = m.nxt[d][p as usize];

                    if q != NONE && !occupied[q as usize] {
                        occupied[p as usize] = false;
                        occupied[q as usize] = true;
                        next[i] = q;
                    }
                }

                for &p in &next {
                    occupied[p as usize] = false;
                }

                if next == state {
                    continue;
                }

                next.sort_unstable();

                let ng = g + 1;
                if best.get(&next).map_or(true, |&b| ng < b) {
                    let nf = (ng + h(&next)) as usize;

                    if nf >= buckets.len() {
                        buckets.resize_with(nf + 1, Vec::new);
                    }

                    best.insert(next.clone(), ng);
                    buckets[nf].push((next, ng));
                }
            }
        }
    }

    panic!("no way to get every robot into a shelter");
}

fn main() {
    let input = fs::read_to_string(std::env::args().nth(1).unwrap_or("input.txt".into()))
        .expect("failed to read file");

    let mut res1: u64 = 1;
    let mut res2: u64 = 1;

    // Regions are separated by blank lines
    for region in input.replace("\r\n", "\n").trim().split("\n\n") {
        let maze = Maze::parse(region);
        res1 *= solution1(&maze) as u64;
        res2 *= solution2(&maze) as u64;
    }

    println!("part 1: {}", res1);
    println!("part 2: {}", res2);
}
