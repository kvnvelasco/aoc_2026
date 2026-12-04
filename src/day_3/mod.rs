use std::collections::HashSet;

pub fn solve_a(input: &'static str) -> isize {
    let lines = input
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut count = 0isize;
    for (idx, line) in lines.iter().enumerate() {
        for (char_idx, char) in line.iter().enumerate() {
            if *char != '#' {
                continue;
            }

            // progressively find each larger and larger square going outwards to the bottom right until we
            // find them all
            let mut size = 1;
            loop {
                match (
                    line.get(char_idx + size),
                    lines.get(idx + size).and_then(|l| l.get(char_idx)),
                    lines.get(idx + size).and_then(|l| l.get(char_idx + size)),
                ) {
                    (Some('#'), Some('#'), Some('#')) => count += 1,
                    (Some(_), Some(_), Some(_)) => {}
                    _ => break,
                }

                size += 1;
            }
        }
    }
    count as isize
}

pub fn solve_b(input: &'static str) -> isize {
    // ok don't be too clever ugh
    //
    // so the idea here is that if we get all the points and just check
    // every point against every other point (in pairs) and we get their delta row
    // and delta column.
    //
    // we can apply that to the other two missing points. if they exist in the set
    // then we have a square
    // awefjalwiefj awlekfja

    let pts: Vec<(i64, i64)> = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.trim()
                .bytes()
                .enumerate()
                .filter(|&(_, ch)| ch == b'#')
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect();

    let set: HashSet<(i64, i64)> = pts.iter().copied().collect();

    let mut n = 0;
    for &a in &pts {
        for &b in &pts {
            if a == b {
                continue;
            }
            let (delta_rows, delta_cols) = (b.0 - a.0, b.1 - a.1);
            let c = (b.0 - delta_cols, b.1 + delta_rows);
            let d = (a.0 - delta_cols, a.1 + delta_rows);
            if set.contains(&c) && set.contains(&d) {
                n += 1;
            }
        }
    }
    n / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a() {
        let result = solve_a(include_str!("test_input.txt"));

        assert_eq!(result, 30);
    }

    #[test]
    fn run_a() {
        let result = solve_a(include_str!("input.txt"));

        assert_eq!(result, 387);
    }

    #[test]
    fn test_b() {
        let result = solve_b(include_str!("test_input.txt"));
        assert_eq!(result, 196);
    }

    #[test]
    fn run_b() {
        let result = solve_b(include_str!("input.txt"));
        assert_eq!(result, 1916);
    }
}
