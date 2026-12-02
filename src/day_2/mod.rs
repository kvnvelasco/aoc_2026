const SEQ: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

// Sort by this sequence it's optimal
const MAX_SEQUENCE: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

pub fn a(input: &'static str) -> usize {
    let chars = input.chars().filter(|c| *c != '\n');
    let mut current_position = 'r';

    let mut distance_travelled = 0usize;
    for char in chars {
        let offset = SEQ
            .iter()
            .enumerate()
            .find(|(_idx, it)| **it == current_position)
            .map(|x| x.0)
            .unwrap();

        let mut in_place = SEQ;
        in_place.rotate_left(offset);

        let mut target = in_place
            .iter()
            .enumerate()
            .find(|(_idx, it)| **it == char)
            .map(|v| v.0)
            .unwrap();

        if target == 0 {
            target = 6;
        };

        distance_travelled += target;
        current_position = char;
    }

    distance_travelled
}

pub fn b(input: &'static str) -> usize {
    let mut input = input.chars().filter(|c| *c != '\n').collect::<Vec<_>>();

    input.sort_by(|c1, c2| {
        let c1_idx = MAX_SEQUENCE
            .iter()
            .enumerate()
            .find(|c| c.1 == c1)
            .map(|c| c.0)
            .unwrap();

        let c2_idx = MAX_SEQUENCE
            .iter()
            .enumerate()
            .find(|c| c.1 == c2)
            .map(|c| c.0)
            .unwrap();

        c1_idx.cmp(&c2_idx)
    });

    let chars = input.into_iter();
    let mut current_position = 'r';

    let mut distance_travelled = 0usize;
    for char in chars {
        let offset = SEQ
            .iter()
            .enumerate()
            .find(|(_idx, it)| **it == current_position)
            .map(|x| x.0)
            .unwrap();

        let mut in_place = SEQ;
        in_place.rotate_left(offset);

        let mut target = in_place
            .iter()
            .enumerate()
            .find(|(_idx, it)| **it == char)
            .map(|v| v.0)
            .unwrap();

        if target == 0 {
            target = 6;
        };

        distance_travelled += target;
        current_position = char;
    }

    distance_travelled
}

#[cfg(test)]
mod tests {

    const INPUT: &'static str = include_str!("input.txt");

    use crate::day_2::{a, b};

    #[test]
    fn test_a() {
        assert_eq!(a("obbvb"), 16);
    }

    #[test]
    fn run_a() {
        assert_eq!(a(INPUT), 3672);
    }

    #[test]
    fn test_b() {
        assert_eq!(b("obbvb"), 25);
    }

    #[test]
    fn run_b() {
        assert_eq!(b(INPUT), 5959);
    }
}
