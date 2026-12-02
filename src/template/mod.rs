const INPUT: &'static str = include_str!("input.txt");
const TEST_INPUT: &'static str = include_str!("test_input.txt");

fn small_a() {
    let input = TEST_INPUT;
}

fn full_a() {
    let input = INPUT;
}

fn small_b() {}

fn full_b() {}

#[cfg(test)]
mod tests {
    use crate::day_2::{full_a, full_b, small_a, small_b};

    #[test]
    fn test_a() {
        small_a()
    }

    #[test]
    fn run_a() {
        full_a();
    }

    #[test]
    fn test_b() {
        small_b();
    }

    #[test]
    fn run_b() {
        full_b();
    }
}
