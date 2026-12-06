use itertools::Itertools;
use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::iter;
use std::sync::LazyLock;

static PUSH_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d)]$").unwrap());
static MULTIPLY_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\*(\d)]$").unwrap());
static DIVIDE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[/(\d)]$").unwrap());
static REPLACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d)->(\d)]$").unwrap());

pub fn part1(input: &str) -> String {
    let operations = input.split(" ").map(parse_operation).collect_vec();

    simulate(0, 0, &operations)
        .unique()
        .sum::<u32>()
        .to_string()
}

type Operation = Box<dyn Fn(u32) -> u32>;

fn parse_operation(input: &str) -> Operation {
    if input == "[oct]" {
        Box::new(oct)
    } else if input == "[bksp]" {
        Box::new(bksp)
    } else if let Some(captures) = PUSH_REGEX.captures(input) {
        let value = captures.get(1).unwrap().as_str().parse::<u32>().unwrap();

        Box::new(move |i: u32| push(i, value))
    } else if let Some(captures) = MULTIPLY_REGEX.captures(input) {
        let value = captures.get(1).unwrap().as_str().parse::<u32>().unwrap();

        Box::new(move |i: u32| i * value)
    } else if let Some(captures) = DIVIDE_REGEX.captures(input) {
        let value = captures.get(1).unwrap().as_str().parse::<u32>().unwrap();

        Box::new(move |i: u32| i / value)
    } else if let Some(captures) = REPLACE_REGEX.captures(input) {
        let from = captures.get(1).unwrap().as_str().parse::<u32>().unwrap();
        let to = captures.get(2).unwrap().as_str().parse::<u32>().unwrap();

        Box::new(move |i: u32| replace(i, from, to))
    } else {
        panic!("Unknown operation: {input}")
    }
}

fn push(input: u32, value: u32) -> u32 {
    input * 10 + value
}

fn replace(i: u32, from: u32, to: u32) -> u32 {
    i.to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap()
}

fn oct(input: u32) -> u32 {
    let mut remainder = input;
    let mut result: Vec<u32> = vec![];

    while remainder > 0 {
        result.push(remainder % 8);
        remainder = remainder / 8;
    }

    result.iter().rev().fold(0, |acc, &d| acc * 10 + d)
}

fn bksp(input: u32) -> u32 {
    input / 10
}

fn simulate<'a>(
    i: u32,
    depth: u32,
    operations: &'a Vec<Operation>,
) -> Box<dyn Iterator<Item = u32> + 'a> {
    if depth == 3 {
        return Box::new(iter::once(i));
    }

    Box::new(
        operations
            .iter()
            .flat_map(move |op| simulate(op(i), depth + 1, operations))
            .chain(simulate(i, depth + 1, operations)),
    )
}

pub fn part2(input: &str) -> String {
    let operations = input.split(" ").map(parse_operation).collect_vec();

    simulate_2(&operations).into_iter().sum::<u32>().to_string()
}

fn simulate_2(operations: &Vec<Operation>) -> HashSet<u32> {
    let mut queue = VecDeque::from([0]);
    let mut seen: HashSet<u32> = HashSet::new();

    while let Some(next) = queue.pop_front() {
        if seen.contains(&next) || next >= 10_000 {
            continue;
        }

        seen.insert(next);

        for op in operations {
            queue.push_back(op(next));
        }
    }

    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(part1(input), "4268");
    }

    #[test]
    fn test_push() {
        assert_eq!(parse_operation("[5]")(10), 105);
        assert_eq!(parse_operation("[5]")(0), 5);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(parse_operation("[*5]")(10), 50);
        assert_eq!(parse_operation("[*5]")(0), 0);
    }

    #[test]
    fn test_divide() {
        assert_eq!(parse_operation("[/5]")(10), 2);
        assert_eq!(parse_operation("[/5]")(12), 2);
        assert_eq!(parse_operation("[/5]")(0), 0);
    }

    #[test]
    fn test_replace() {
        assert_eq!(parse_operation("[5->2]")(15), 12);
        assert_eq!(parse_operation("[5->2]")(10), 10);
        assert_eq!(parse_operation("[0->8]")(0), 8);
    }

    #[test]
    fn test_oct() {
        assert_eq!(parse_operation("[oct]")(123), 173);
        assert_eq!(parse_operation("[oct]")(173), 255);
        assert_eq!(parse_operation("[oct]")(900), 1604);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(parse_operation("[bksp]")(26), 2);
        assert_eq!(parse_operation("[bksp]")(2), 0);
        assert_eq!(parse_operation("[bksp]")(0), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), "35332647");
    }
}
