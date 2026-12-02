use itertools::Itertools;
use phf::phf_map;
use std::iter;

const START: i32 = 6;

const CHAR_MAP: phf::Map<char, i32> = phf_map! {
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    'r' => 6,
};

pub fn part1(input: &str) -> String {
    iter::once(START)
        .chain(input.chars().map(|c| CHAR_MAP[&c]))
        .tuple_windows()
        .map(distance)
        .sum::<i32>()
        .to_string()
}

fn distance((a, b): (i32, i32)) -> i32 {
    let result = b - a;

    if result > 0 { result } else { 6 + result }
}

pub fn part2(input: &str) -> String {
    let sorted_input = input.chars().sorted_by_key(|c| CHAR_MAP[c]).rev().join("");

    part1(sorted_input.as_str())
}

pub fn run(input: &str) -> (String, String) {
    (part1(input), part2(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), "16");
    }

    #[test]
    fn test_part1_example_2() {
        assert_eq!(part1("roygbv"), "11");
    }

    #[test]
    fn test_part1_example_3() {
        assert_eq!(part1("vbgyor"), "30");
    }

    #[test]
    fn test_part1_example_4() {
        assert_eq!(part1("vvvvvv"), "35");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), "32");
    }

    #[test]
    fn test_part2_example_2() {
        assert_eq!(part2("vrvbvg"), "33");
    }

    #[test]
    fn test_part2_example_3() {
        assert_eq!(part2("groovyyoyo"), "55");
    }

    #[test]
    fn test_part2_example_4() {
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
