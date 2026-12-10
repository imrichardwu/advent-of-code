use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

type Adj = HashMap<i32, HashSet<i32>>;

fn solution(
    grid: &HashMap<i32, Vec<i32>>,
    anchors: [(i32, (i32, i32)); 3],
    target: i32,
) -> (i32, i32) {
    let mut adj: Adj = HashMap::new();
    for (&a, bs) in grid {
        for &b in bs {
            adj.entry(a).or_default().insert(b);
            adj.entry(b).or_default().insert(a);
        }
    }

    let bfs = |start: i32| -> HashMap<i32, i32> {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(current) = queue.pop_front() {
            let d = dist[&current];
            for &next in &adj[&current] {
                if !dist.contains_key(&next) {
                    dist.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }
        dist
    };

    // lay the grid out in its own coordinates: pick a corner `a` (degree 2) and the
    // corner `b` at the end of the same side; then x and y follow from the distances
    let n = (adj.len() as f64).sqrt().round() as i32;
    let a = *adj.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let da = bfs(a);
    let b = *adj
        .iter()
        .find(|(k, v)| v.len() == 2 && da[k] == n - 1)
        .unwrap()
        .0;
    let db = bfs(b);
    let pos: HashMap<i32, (i32, i32)> = adj
        .keys()
        .map(|&k| {
            (
                k,
                (
                    (da[&k] - db[&k] + n - 1) / 2,
                    (da[&k] + db[&k] - (n - 1)) / 2,
                ),
            )
        })
        .collect();

    // try every flip/rotation plus a shift that puts all three anchors in place
    for (m00, m01, m10, m11) in [
        (1, 0, 0, 1),
        (0, -1, 1, 0),
        (-1, 0, 0, -1),
        (0, 1, -1, 0),
        (-1, 0, 0, 1),
        (1, 0, 0, -1),
        (0, 1, 1, 0),
        (0, -1, -1, 0),
    ] {
        let apply = |p: (i32, i32)| (m00 * p.0 + m01 * p.1, m10 * p.0 + m11 * p.1);
        let (id0, (ax0, ay0)) = anchors[0];
        let p0 = apply(pos[&id0]);
        let (tx, ty) = (ax0 - p0.0, ay0 - p0.1);
        let place = |id: i32| {
            let p = apply(pos[&id]);
            (p.0 + tx, p.1 + ty)
        };
        if anchors.iter().all(|&(id, xy)| place(id) == xy) {
            return place(target);
        }
    }

    panic!("no orientation matches all three anchors");
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let grid: HashMap<i32, Vec<i32>> = input
        .lines()
        .map(|line| {
            let (key, rest) = line.split_once('-').expect("missing '-'");
            let values: Vec<i32> = rest
                .split(',')
                .map(|s| s.parse().expect("invalid number"))
                .collect();
            (key.parse().expect("invalid key"), values)
        })
        .collect();

    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    println!("{:?}", solution(&grid, anchors, 2026));
}
