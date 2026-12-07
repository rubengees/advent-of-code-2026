use itertools::Itertools;
use std::collections::{HashMap, HashSet};

pub fn part1(input: &str) -> String {
    let map = parse(input);

    let mut seen: HashSet<&u32> = map
        .iter()
        .filter_map(|(x, edges)| if edges.len() < 4 { Some(x) } else { None })
        .collect();

    let mut current_layer = seen.clone();

    while current_layer.len() > 1 {
        current_layer = current_layer
            .into_iter()
            .flat_map(|curr| map.get(curr).unwrap().iter().filter(|x| !seen.contains(x)))
            .collect();

        for x in current_layer.iter().cloned() {
            seen.insert(x);
        }
    }

    current_layer.iter().next().unwrap().to_string()
}

fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut result: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in input.lines() {
        let Some((left, right)) = line.split_once("-") else {
            continue;
        };

        let left = left.parse::<u32>().unwrap();
        let mut right = right
            .split(",")
            .map(|x| x.parse::<u32>().unwrap())
            .collect_vec();

        for x in right.iter() {
            result.entry(*x).or_insert(vec![]).push(left);
        }

        result.entry(left).or_insert(vec![]).append(&mut right);
    }

    result
}

pub fn part2(_input: &str) -> String {
    "TODO".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const INPUT: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), "6");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), "TODO");
    }
}
