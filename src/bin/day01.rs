const INPUT: &str = include_str!("../../inputs/day01.txt");

fn part1(input: &str) -> i64 {
    input.lines().count() as i64
}

fn part2(_input: &str) -> i64 {
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
line one
line two";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 2);
    }
}
