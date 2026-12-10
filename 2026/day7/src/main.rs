use std::{collections::HashMap, fs};

const EPS: f64 = 1e-6;

/// One linear equation, solved independently for x and y:
/// `sum(coef * location) = rhs`.
struct Equation {
    terms: Vec<(usize, f64)>,
    rhs: (f64, f64),
}

fn parse_pair(s: &str) -> (f64, f64) {
    let (x, y) = s.split_once(',').expect("missing ','");
    // i64::from_str accepts a leading '+', so "+8" and "-0" parse fine
    (
        x.trim().parse::<i64>().expect("invalid x") as f64,
        y.trim().parse::<i64>().expect("invalid y") as f64,
    )
}

/// Turns every instruction into an equation, so a location can be worked out
/// from instructions that mention it in either direction:
///   X is at a,b          ->  X = (a,b)
///   Y is dx,dy from X    ->  Y - X = (dx,dy)
///   Z is between X and Y ->  2Z - X - Y = 0
fn parse(input: &str) -> (Vec<Equation>, HashMap<String, usize>) {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut id = |name: &str| {
        let next = ids.len();
        *ids.entry(name.to_string()).or_insert(next)
    };

    let mut equations = Vec::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (name, rest) = line.split_once(" is ").expect("missing ' is '");
        let target = id(name.trim());

        let equation = if let Some(coords) = rest.strip_prefix("at ") {
            Equation {
                terms: vec![(target, 1.0)],
                rhs: parse_pair(coords),
            }
        } else if let Some(names) = rest.strip_prefix("between ") {
            let (a, b) = names.trim().split_once(" and ").expect("missing ' and '");
            let (a, b) = (id(a.trim()), id(b.trim()));
            Equation {
                terms: vec![(target, 2.0), (a, -1.0), (b, -1.0)],
                rhs: (0.0, 0.0),
            }
        } else {
            let (delta, from) = rest.trim().split_once(" from ").expect("missing ' from '");
            let from = id(from.trim());
            Equation {
                terms: vec![(target, 1.0), (from, -1.0)],
                rhs: parse_pair(delta),
            }
        };
        equations.push(equation);
    }

    (equations, ids)
}

/// Gaussian elimination (reduced row echelon form) over all equations.
/// Returns the position of every location that is uniquely determined.
fn solve(equations: &[Equation], n: usize) -> Vec<Option<(f64, f64)>> {
    // columns: n unknowns, then the x and y right-hand sides
    let mut rows: Vec<Vec<f64>> = equations
        .iter()
        .map(|eq| {
            let mut row = vec![0.0; n + 2];
            for &(var, coef) in &eq.terms {
                row[var] += coef;
            }
            row[n] = eq.rhs.0;
            row[n + 1] = eq.rhs.1;
            row
        })
        .collect();

    let mut pivot_row_of = vec![None; n];
    let mut next_row = 0;
    for col in 0..n {
        // partial pivoting: pick the largest remaining entry in this column
        let Some(best) = (next_row..rows.len())
            .max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs()))
            .filter(|&r| rows[r][col].abs() > EPS)
        else {
            continue;
        };
        rows.swap(next_row, best);

        let pivot = rows[next_row][col];
        rows[next_row].iter_mut().for_each(|v| *v /= pivot);

        let pivot_values = rows[next_row].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let factor = row[col];
            if i != next_row && factor.abs() > 0.0 {
                row.iter_mut()
                    .zip(&pivot_values)
                    .for_each(|(v, p)| *v -= factor * p);
            }
        }

        pivot_row_of[col] = Some(next_row);
        next_row += 1;
    }

    // a location is known only if its row involves no free (undetermined) location
    (0..n)
        .map(|var| {
            let row = &rows[pivot_row_of[var]?];
            let determined = (0..n).all(|j| j == var || row[j].abs() < EPS);
            determined.then(|| (row[n], row[n + 1]))
        })
        .collect()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read file");
    let (equations, ids) = parse(&input);
    let positions = solve(&equations, ids.len());

    for name in ["SHOVEL", "X"] {
        match ids.get(name).and_then(|&id| positions[id]) {
            Some((x, y)) => println!("{name}: {},{}", x.round() as i64, y.round() as i64),
            None => println!("{name}: not uniquely determined"),
        }
    }
}
