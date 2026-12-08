use itertools::Itertools;
use std::collections::{HashMap, HashSet};

pub fn part1(input: &str) -> String {
    let map = parse(input);

    let mut seen: HashSet<&u32> = map
        .iter()
        .filter_map(|(x, edges)| if edges.len() < 4 { Some(x) } else { None })
        .collect();

    let mut current_layer = seen.clone();

    // Move inwards layer by layer until all values in the map are consumed. The last layer contains
    // only one item which is the center we are looking for.
    while current_layer.len() > 1 {
        current_layer = current_layer
            .into_iter()
            .flat_map(|curr| map[curr].iter().filter(|x| !seen.contains(x)))
            .collect();

        for x in current_layer.iter().cloned() {
            seen.insert(x);
        }
    }

    current_layer.iter().next().unwrap().to_string()
}

fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut result = HashMap::new();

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

const COORDINATES_ONE: (usize, usize) = (47, 30);
const COORDINATES_TWO: (usize, usize) = (29, 59);
const COORDINATES_THREE: (usize, usize) = (56, 35);

// Found manually.
const START_X: usize = 20;
const START_Y: usize = 26;

// Loop until the coordinates for ID 1 match the puzzle to avoid having to rotate the coordinate
// matrix. Might be a contender for the worst AoC solution.
pub fn part2(input: &str) -> String {
    loop {
        let coordinates = calculate_coordinates(&parse(input));

        if coordinates[&1] != COORDINATES_ONE
            || coordinates[&2] != COORDINATES_TWO
            || coordinates[&3] != COORDINATES_THREE
        {
            continue;
        }

        let (x, y) = coordinates[&2026];

        return format!("{x},{y}");
    }
}

fn calculate_coordinates(map: &HashMap<u32, Vec<u32>>) -> HashMap<u32, (usize, usize)> {
    let &start = map
        .iter()
        .find_map(|(x, values)| if values.len() == 2 { Some(x) } else { None })
        .unwrap();

    // Build the top border by picking a random corner and collecting all connections to the next
    // corner. Could also be the bottom or a side border so we would need to rotate the coordinate
    // matrix later based on the three reference coordinates.
    let mut top_border = vec![start];

    while let Some(next) = map
        .get(top_border.last().unwrap())
        .unwrap()
        .iter()
        .find(|x| !top_border.contains(x) && map.get(x).unwrap().len() <= 3)
    {
        top_border.push(*next);

        if map.get(next).unwrap().len() == 2 {
            break;
        }
    }

    let mut coordinates: HashMap<u32, (usize, usize)> = top_border
        .iter()
        .enumerate()
        .map(|(index, &x)| (x, (START_X + index, START_Y)))
        .collect();

    let mut reverse_coordinates: HashMap<(usize, usize), u32> = coordinates
        .clone()
        .into_iter()
        .map(|(k, v)| (v, k))
        .collect();

    let width = coordinates.len();

    // Walk through the lines from top to bottom by looking up the connections of the position
    // above which can only have one connection that is not in the coordinates yet.
    for y in START_Y + 1..width + START_Y {
        for x in START_X..width + START_X {
            let candidates = map
                .get(reverse_coordinates.get(&(x, y - 1)).unwrap())
                .unwrap();

            let next = candidates
                .iter()
                .filter(|x| !coordinates.contains_key(x))
                .collect_vec();

            coordinates.insert(*next[0], (x, y));
            reverse_coordinates.insert((x, y), *next[0]);
        }
    }

    coordinates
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

    // No test since the solution only works for the real input, not the test input.
}
