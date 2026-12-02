//! Day 1: Dusty Shed
//!
//! Input: one container ID per line.
//! Part 1: multiply the 3 IDs that appear MOST often.
//! Part 2: multiply the 3 IDs that appear LEAST often.
//!
//! Plan for both parts:
//!   1. turn each line into a number
//!   2. count how many times each number appears (HashMap: id -> count)
//!   3. keep the 3 best (id, count) pairs in one pass (no sorting)
//!   4. multiply the 3 IDs

// HashMap = key -> value lookup. Here: ID -> how many times we saw it.
use std::collections::HashMap;

// include_str! puts the whole input file into the program when it compiles,
// so there's no file-reading code. The path is relative to this file.
const INPUT: &str = include_str!("../../inputs/day01.txt");

/// Multiply the 3 most common IDs. Example answer: 57 * 43 * 76 = 186276.
fn part1(input: &str) -> i64 {
    // `let (a, b, c) = ...` unpacks the 3-slot tuple the last fold returns.
    let (a, b, c) = input
        // split the text into lines ("57", "57", "55", ...)
        .lines()
        // turn each line into a number. trim() drops stray spaces or \r;
        // parse::<i64>() picks the number type; unwrap() crashes if a line
        // isn't a number (fine for AoC, the input is always valid).
        .map(|line| line.trim().parse::<i64>().unwrap())
        // fold = walk the items while carrying one value along.
        // Here the value is a HashMap that starts empty.
        // `mut acc` because we change the map; `id` is the current number.
        .fold(HashMap::new(), |mut acc, id| {
            // entry(id): find this ID's slot; or_insert(0): create it at 0 if
            // it's new; `*... += 1`: add 1 to the count inside the slot.
            *acc.entry(id).or_insert(0) += 1;
            // hand the map on to the next item (no `;` = this is the value)
            acc
        })
        // take the map apart into (id, count) pairs.
        // into_iter() consumes the map; .values() would lose the IDs.
        .into_iter()
        // Second fold: keep the 3 pairs with the HIGHEST counts.
        // a = 1st place, b = 2nd, c = 3rd. Each slot is (id, count):
        // .0 is the ID, .1 is the count.
        // Start at count 0, so any real count beats an empty slot.
        .fold(((0, 0), (0, 0), (0, 0)), |(a, b, c), (id, count)| {
            if count > a.1 {
                // new 1st place: old 1st -> 2nd, old 2nd -> 3rd, old 3rd drops out
                ((id, count), a, b)
            } else if count > b.1 {
                // new 2nd place: old 2nd -> 3rd
                (a, (id, count), b)
            } else if count > c.1 {
                // new 3rd place: old 3rd drops out
                (a, b, (id, count))
            } else {
                // not in the top 3: keep the slots as they are
                (a, b, c)
            }
        });
    // Ties: `>` means an ID with the SAME count as a slot doesn't replace it.
    // HashMap order is random, so a tie at 3rd place could change the answer.
    // Checked: my input has no tie at 3rd place.

    // multiply the 3 IDs (.0, not the counts .1).
    // No `;` on the last line = this is what the function returns.
    a.0 * b.0 * c.0
}

/// Multiply the 3 least common IDs. Example answer: 55 * 45 * 78 = 193050.
/// Same as part1 with two changes, marked CHANGED below.
fn part2(input: &str) -> i64 {
    let (a, b, c) = input
        .lines()
        .map(|line| line.trim().parse::<i64>().unwrap())
        // count each ID, same as part1
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id).or_insert(0) += 1;
            acc
        })
        .into_iter()
        // Keep the 3 pairs with the LOWEST counts.
        // CHANGED 1: start each slot at usize::MAX (the biggest possible count),
        // so the first real count is always lower and gets in.
        // Starting at 0 would never work: no count is lower than 0, so nothing
        // gets in and the answer is 0 * 0 * 0 = 0.
        // usize is the usual type for counts; it also tells Rust the counts' type.
        .fold(((0, usize::MAX), (0, usize::MAX), (0, usize::MAX)), |(a, b, c), (id, count)| {
            // CHANGED 2: `<` instead of `>`: a lower count wins the slot.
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

// TODO: part1 and part2 repeat the counting. Could move it into a helper:
//   fn count_ids(input: &str) -> HashMap<i64, usize>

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
