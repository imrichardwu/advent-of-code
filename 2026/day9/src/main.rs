use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn connections(tile: char) -> Vec<Direction> {
    use Direction::*;

    match tile {
        '|' => vec![Up, Down],
        '-' => vec![Left, Right],
        'F' => vec![Down, Right],
        '7' => vec![Down, Left],
        'L' => vec![Up, Right],
        'J' => vec![Up, Left],
        _ => vec![],
    }
}

fn opposite(dir: Direction) -> Direction {
    use Direction::*;

    match dir {
        Up => Down,
        Down => Up,
        Left => Right,
        Right => Left,
    }
}

fn get_neighbor(
    row: usize,
    col: usize,
    dir: Direction,
    rows: usize,
    cols: usize,
) -> Option<(usize, usize)> {
    use Direction::*;

    let (nr, nc) = match dir {
        Up => (row.checked_sub(1)?, col),
        Down => (row + 1, col),
        Left => (row, col.checked_sub(1)?),
        Right => (row, col + 1),
    };

    if nr >= rows || nc >= cols {
        return None;
    }

    Some((nr, nc))
}

// PART 1

fn find_shape(required: &Vec<Direction>, forbidden: &Vec<Direction>) -> Option<char> {
    let shapes = ['|', '-', 'F', '7', 'L', 'J'];

    let mut possible = Vec::new();

    for shape in shapes {
        let dirs = connections(shape);

        let valid = required.iter().all(|dir| dirs.contains(dir))
            && forbidden.iter().all(|dir| !dirs.contains(dir));

        if valid {
            possible.push(shape);
        }
    }

    if possible.len() == 1 {
        Some(possible[0])
    } else {
        None
    }
}

fn solution1(grid: &mut Vec<Vec<char>>) -> i64 {
    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        let mut changed = false;

        for row in 0..rows {
            for col in 0..cols {
                if grid[row][col] != '.' {
                    continue;
                }

                let mut required = Vec::new();
                let mut forbidden = Vec::new();

                let directions = [
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ];

                for dir in directions {
                    let neighbor = get_neighbor(row, col, dir, rows, cols);

                    if neighbor.is_none() {
                        forbidden.push(dir);
                        continue;
                    }

                    let (nr, nc) = neighbor.unwrap();
                    let tile = grid[nr][nc];

                    if tile == '#' {
                        forbidden.push(dir);
                    } else if tile != '.' {
                        let neighbor_connections = connections(tile);

                        if neighbor_connections.contains(&opposite(dir)) {
                            required.push(dir);
                        } else {
                            forbidden.push(dir);
                        }
                    }
                }

                if let Some(shape) = find_shape(&required, &forbidden) {
                    grid[row][col] = shape;
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    calculate_cost(grid)
}

// PART 2

// Remove shapes that cannot connect correctly to their neighbors.

fn propagate(domains: &mut Vec<Vec<Vec<char>>>) -> bool {
    let rows = domains.len();
    let cols = domains[0].len();

    let directions = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    loop {
        let mut changed = false;

        for row in 0..rows {
            for col in 0..cols {
                if domains[row][col].is_empty() {
                    continue;
                }

                let mut possible = Vec::new();

                for &shape in &domains[row][col] {
                    let mut valid = true;

                    for dir in directions {
                        let connects = connections(shape).contains(&dir);

                        let neighbor = get_neighbor(row, col, dir, rows, cols);

                        let Some((nr, nc)) = neighbor else {
                            if connects {
                                valid = false;
                            }
                            continue;
                        };

                        let neighbor_domain = &domains[nr][nc];

                        // Obstruction: cannot connect.
                        if neighbor_domain.is_empty() {
                            if connects {
                                valid = false;
                            }
                            continue;
                        }

                        // The neighboring tile must agree with us.
                        let supported = neighbor_domain
                            .iter()
                            .any(|&tile| connections(tile).contains(&opposite(dir)) == connects);

                        if !supported {
                            valid = false;
                        }
                    }

                    if valid {
                        possible.push(shape);
                    }
                }

                if possible.is_empty() {
                    return false;
                }

                if possible.len() != domains[row][col].len() {
                    changed = true;
                    domains[row][col] = possible;
                }
            }
        }

        if !changed {
            break;
        }
    }

    true
}

// Check whether the forced connections already create a smaller loop.

fn has_premature_cycle(domains: &Vec<Vec<Vec<char>>>) -> bool {
    let rows = domains.len();
    let cols = domains[0].len();

    let directions = [Direction::Right, Direction::Down];

    let mut graph = vec![Vec::new(); rows * cols];
    let mut total = 0;

    for row in 0..rows {
        for col in 0..cols {
            if domains[row][col].is_empty() {
                continue;
            }

            total += 1;

            let id = row * cols + col;

            for dir in directions {
                let neighbor = get_neighbor(row, col, dir, rows, cols);

                let Some((nr, nc)) = neighbor else {
                    continue;
                };

                if domains[nr][nc].is_empty() {
                    continue;
                }

                // Is this connection required by every possible shape?
                let forced = domains[row][col]
                    .iter()
                    .all(|&tile| connections(tile).contains(&dir));

                if forced {
                    let neighbor_id = nr * cols + nc;

                    graph[id].push(neighbor_id);
                    graph[neighbor_id].push(id);
                }
            }
        }
    }

    let mut visited = vec![false; rows * cols];

    for start in 0..rows * cols {
        if graph[start].is_empty() || visited[start] {
            continue;
        }

        let mut stack = vec![start];
        let mut component = Vec::new();

        visited[start] = true;

        while let Some(node) = stack.pop() {
            component.push(node);

            for &next in &graph[node] {
                if !visited[next] {
                    visited[next] = true;
                    stack.push(next);
                }
            }
        }

        // A fully closed component smaller than the board
        // can never become part of the single giant loop.
        let is_cycle = component.iter().all(|&node| graph[node].len() == 2);

        if is_cycle && component.len() < total {
            return true;
        }
    }

    false
}

// Check whether all completed traces form one connected component.

fn is_connected(domains: &Vec<Vec<Vec<char>>>) -> bool {
    let rows = domains.len();
    let cols = domains[0].len();

    let directions = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    let mut start = None;
    let mut total = 0;

    for row in 0..rows {
        for col in 0..cols {
            if !domains[row][col].is_empty() {
                total += 1;

                if start.is_none() {
                    start = Some((row, col));
                }
            }
        }
    }

    let Some((row, col)) = start else {
        return false;
    };

    let mut visited = vec![vec![false; cols]; rows];
    let mut stack = vec![(row, col)];

    visited[row][col] = true;

    let mut count = 0;

    while let Some((r, c)) = stack.pop() {
        count += 1;

        let tile = domains[r][c][0];

        for dir in directions {
            if !connections(tile).contains(&dir) {
                continue;
            }

            let Some((nr, nc)) = get_neighbor(r, c, dir, rows, cols) else {
                continue;
            };

            if visited[nr][nc] {
                continue;
            }

            let neighbor = domains[nr][nc][0];

            if connections(neighbor).contains(&opposite(dir)) {
                visited[nr][nc] = true;
                stack.push((nr, nc));
            }
        }
    }

    count == total
}

// Backtracking to find a valid arrangement.

fn solve(domains: &mut Vec<Vec<Vec<char>>>) -> bool {
    // Reduce possibilities using neighboring constraints.
    if !propagate(domains) {
        return false;
    }

    // Reject smaller closed loops.
    if has_premature_cycle(domains) {
        return false;
    }

    let rows = domains.len();
    let cols = domains[0].len();

    // Find the cell with the fewest remaining possibilities.
    let mut best = None;
    let mut min_options = 7;

    for row in 0..rows {
        for col in 0..cols {
            let len = domains[row][col].len();

            if len > 1 && len < min_options {
                min_options = len;
                best = Some((row, col));
            }
        }
    }

    if best.is_none() {
        return is_connected(domains);
    }

    let (row, col) = best.unwrap();
    let options = domains[row][col].clone();

    // Try every possible shape.
    for shape in options {
        let mut next = domains.clone();

        next[row][col] = vec![shape];

        if solve(&mut next) {
            *domains = next;
            return true;
        }
    }

    false
}

fn solution2(grid: &mut Vec<Vec<char>>) -> i64 {
    let rows = grid.len();
    let cols = grid[0].len();

    let shapes = ['|', '-', 'F', '7', 'L', 'J'];

    // Each cell gets a list of possible shapes.
    let mut domains = vec![vec![Vec::new(); cols]; rows];

    for row in 0..rows {
        for col in 0..cols {
            domains[row][col] = match grid[row][col] {
                '#' => vec![],
                '.' => shapes.to_vec(),
                tile => vec![tile],
            };
        }
    }

    // Find a complete valid loop.
    if !solve(&mut domains) {
        panic!("No valid circuit found");
    }

    // Copy the solved shapes back into the grid.
    for row in 0..rows {
        for col in 0..cols {
            if !domains[row][col].is_empty() {
                grid[row][col] = domains[row][col][0];
            }
        }
    }

    calculate_cost(grid)
}

fn calculate_cost(grid: &Vec<Vec<char>>) -> i64 {
    let mut total = 0;

    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            let base_cost = match grid[row][col] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => continue,
            };

            let position_factor = 1 + row as i64 + 1000 * col as i64;

            total += base_cost * position_factor;
        }
    }

    total
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");

    let mut grid: Vec<Vec<char>> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let res = solution2(&mut grid);
    println!("{}", res);
}
