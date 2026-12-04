//! Day 2: Fulminating Farmland

use std::collections::HashMap;

fn main() {
    // Puzzle input is just a long string
    let input = advent_of_code_2026::read_clipboard();
    eprintln!("Clipboard input:\n{input}");
    println!("{}", calculate_program_distance(&input));
    println!("{}", calculate_max_distance(&input));
}

/// Calculate the distance a robot travels given a program.
///
/// Essentially each waypoint gets a number and we find the distance between them. To wrap around,
/// we check if the difference between two waypoints is non-positive, in which case we add 6 to
/// represent the wrap-around.
fn calculate_program_distance(program: &str) -> u32 {
    let path =
        HashMap::<char, i32>::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    // Could've also done the above with something like "roygbv".chars().enumerate().map(<flip>)
    let res = program.chars().fold((0, 'r'), |acc, c| {
        let curr = path.get(&acc.1).unwrap();
        let next = path.get(&c).unwrap();
        let wrap = if next - curr < 1 { 6 } else { 0 };
        (acc.0 + (next - curr + wrap), c)
    });
    res.0.cast_unsigned()
}

/// Rearrange a program to maximize distance traveled.
fn rearrange_program(program: &str) -> String {
    let priority: HashMap<_, _> = "rvbgyo"
        .chars()
        .enumerate()
        .map(|(idx, val)| (val, idx))
        .collect();
    let mut program_chars = program.chars().collect::<Vec<_>>();
    program_chars.sort_by_key(|c| priority.get(c).unwrap_or(&0));
    program_chars.iter().collect()
}

/// Calculate the distance for a program rearranged to travel maximum distance.
fn calculate_max_distance(program: &str) -> u32 {
    calculate_program_distance(&rearrange_program(program))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_samples() {
        assert_eq!(calculate_program_distance("obbvb"), 16);
        assert_eq!(calculate_program_distance("roygbv"), 11);
        assert_eq!(calculate_program_distance("vbgyor"), 30);
        assert_eq!(calculate_program_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_part2_samples() {
        assert_eq!(calculate_max_distance("rybryb"), 32);
        assert_eq!(calculate_max_distance("vrvbvg"), 33);
        assert_eq!(calculate_max_distance("groovyyoyo"), 55);
        assert_eq!(calculate_max_distance("roygbvroygbvroygbv"), 103);
    }
}
