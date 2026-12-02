use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn part1(input: &str) -> i64 {
    let (a, b, c) = input
        .lines()
        .map(|line| line.trim().parse::<i64>().unwrap())
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id).or_insert(0) += 1;
            acc
        })
        .into_iter()
        // keep the three (id, count) pairs with the highest counts
        .fold(((0, 0), (0, 0), (0, 0)), |(a, b, c), (id, count)| {
            if count > a.1 {
                ((id, count), a, b)
            } else if count > b.1 {
                (a, (id, count), b)
            } else if count > c.1 {
                (a, b, (id, count))
            } else {
                (a, b, c)
            }
        });

    a.0 * b.0 * c.0
}

fn part2(input: &str) -> i64 {
    let (a, b, c) = input
        .lines()
        .map(|line| line.trim().parse::<i64>().unwrap())
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id).or_insert(0) += 1;
            acc
        })
        .into_iter()
        // keep the three (id, count) pairs with the lowest counts; start at usize::MAX
        // so the first real count is always lower
        .fold(((0, usize::MAX), (0, usize::MAX), (0, usize::MAX)), |(a, b, c), (id, count)| {
            if count < a.1 {
                ((id, count), a, b)
            } else if count < b.1 {
                (a, (id, count), b)
            } else if count < c.1 {
                (a, b, (id, count))
            } else {
                (a, b, c)
            }
        });

    a.0 * b.0 * c.0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        // three most common IDs: 57 (6x), 43 (5x), 76 (4x) -> 57 * 43 * 76
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
