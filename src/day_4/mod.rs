pub fn solve_a(input: &str) -> usize {
    input
        .lines()
        // eat my whole ass utf-8
        .map(|l| min_instructions(l.as_bytes()))
        .sum()
}

fn min_instructions(code: &[u8]) -> usize {
    let chars = code.len();
    // so if we just slowly increase the size until we get a repeating pattern,
    // we the first one we find.. wins? Surely it cant be this stupid.
    //
    for num_chars in 1..=chars {
        let consistent = (0..num_chars).all(|r| {
            let mut seen: Option<u8> = None;
            code[r..].iter().step_by(num_chars).all(|&c| {
                // assuming ? can be anything it always matches the pattern we have so far
                if c == b'?' {
                    return true;
                }
                match seen {
                    None => {
                        seen = Some(c);
                        true
                    }
                    Some(s) => s == c,
                }
            })
        });
        if consistent {
            return num_chars;
        }
    }
    chars
}

pub fn solve_b(input: &'static str) -> isize {
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a() {
        let result = solve_a(include_str!("test_input.txt"));

        assert_eq!(result, 16);
    }

    #[test]
    fn run_a() {
        let result = solve_a(include_str!("input.txt"));

        assert_eq!(result, 8135);
    }

    #[test]
    fn test_b() {
        // test b is free... the fuck?
        let input = include_str!("test_input_b.txt");
        let lines = input.lines();
        let string = lines.collect::<String>();
        let result = solve_a(&string);
        assert_eq!(result, 16);
    }

    #[test]
    fn run_b() {
        let input = include_str!("input.txt");
        let lines = input.lines();
        let string = lines.collect::<String>();
        let result = solve_a(&string);
        assert_eq!(result, 1782);
    }
}
