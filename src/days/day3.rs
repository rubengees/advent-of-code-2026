use itertools::Itertools;
use std::collections::HashSet;

pub fn part1(input: &str) -> String {
    let width = input.lines().next().unwrap_or_default().len();
    let set = input_to_set(input);

    set.iter()
        .cloned()
        .map(|(x, y)| {
            let search_range = 1..usize::min(width - x, width - y);

            search_range
                .filter(|i| {
                    set.contains(&(x + i, y))
                        && set.contains(&(x, y + i))
                        && set.contains(&(x + i, y + i))
                })
                .count()
        })
        .sum::<usize>()
        .to_string()
}

fn input_to_set(input: &str) -> HashSet<(usize, usize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| match c {
                '#' => Some((x, y)),
                _ => None,
            })
        })
        .collect::<HashSet<(usize, usize)>>()
}

pub fn part2(input: &str) -> String {
    let set = input_to_set(input);

    set.iter()
        .cloned()
        .sorted()
        .array_combinations()
        .filter_map(|[(x1, y1), (x2, y2)]| {
            let distance_x = x2.checked_sub(x1)?;
            let distance_y = y2.checked_sub(y1)?;

            // Avoid duplicates
            if distance_x <= 0 {
                return None;
            }

            let t1 = (x1.checked_sub(distance_y)?, y1 + distance_x);
            let t2 = (x2.checked_sub(distance_y)?, y2 + distance_x);

            return if set.contains(&t1) && set.contains(&t2) {
                Some(())
            } else {
                None
            };
        })
        .count()
        .to_string()
}

pub fn run(input: &str) -> (String, String) {
    (part1(input), part2(input))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_part1() {
        let input = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};

        assert_eq!(part1(input), "1");
    }

    #[test]
    fn test_part1_example_2() {
        let input = indoc! {"
            .#..#
            .....
            .....
            .#..#
            .....
        "};

        assert_eq!(part1(input), "1");
    }

    #[test]
    fn test_part1_example_3() {
        let input = indoc! {"
            .....
            .....
            .##..
            .##..
            .....
        "};

        assert_eq!(part1(input), "1");
    }

    #[test]
    fn test_part1_example_4() {
        let input = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};

        assert_eq!(part1(input), "1");
    }

    #[test]
    fn test_part1_example_5() {
        let input = indoc! {"
            #..#
            .##.
            .##.
            #..#
        "};

        assert_eq!(part1(input), "2");
    }

    #[test]
    fn test_part1_example_6() {
        let input = indoc! {"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        "};

        assert_eq!(part1(input), "2");
    }

    #[test]
    fn test_part1_example_7() {
        let input = indoc! {"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        "};

        assert_eq!(part1(input), "2");
    }

    #[test]
    fn test_part1_example_8() {
        let input = indoc! {"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        "};

        assert_eq!(part1(input), "2");
    }

    #[test]
    fn test_part1_example_9() {
        let input = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "};

        assert_eq!(part1(input), "5");
    }

    #[test]
    fn test_part1_example_10() {
        let input = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};

        assert_eq!(part1(input), "30");
    }

    #[test]
    fn test_part2() {
        let input = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};

        assert_eq!(part2(input), "1");
    }

    #[test]
    fn test_part2_example_2() {
        let input = indoc! {"
            .#...
            ....#
            .....
            #....
            ...#.
        "};

        assert_eq!(part2(input), "1");
    }

    #[test]
    fn test_part2_example_3() {
        let input = indoc! {"
            ..#..
            .....
            #...#
            .....
            ..#..
        "};

        assert_eq!(part2(input), "1");
    }

    #[test]
    fn test_part2_example_4() {
        let input = indoc! {"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "};

        assert_eq!(part2(input), "1");
    }

    #[test]
    fn test_part2_example_5() {
        let input = indoc! {"
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        "};

        assert_eq!(part2(input), "6");
    }

    #[test]
    fn test_part2_example_6() {
        let input = indoc! {"
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        "};

        assert_eq!(part2(input), "6");
    }

    #[test]
    fn test_part2_example_7() {
        let input = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};

        assert_eq!(part2(input), "5");
    }

    #[test]
    fn test_part2_example_8() {
        let input = indoc! {"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "};

        assert_eq!(part2(input), "196");
    }
}
