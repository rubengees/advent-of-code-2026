use itertools::Itertools;
use std::collections::HashSet;

pub fn part1(input: &str) -> String {
    let width = input.lines().next().unwrap_or_default().len();

    let set = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| match c {
                '#' => Some((x, y)),
                _ => None,
            })
        })
        .collect::<HashSet<(usize, usize)>>();

    set.iter()
        .map(|(x, y)| {
            let bound = usize::min(width - x, width - y);
            let mut count = 0;

            for i in 1..bound {
                if set.contains(&(x + i, *y))
                    && set.contains(&(*x, y + i))
                    && set.contains(&(x + i, *y + i))
                {
                    count += 1;
                }
            }

            count
        })
        .sum::<u32>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let set = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| match c {
                '#' => Some((x as i32, y as i32)),
                _ => None,
            })
        })
        .collect::<HashSet<(i32, i32)>>();

    set.iter()
        .sorted()
        .permutations(2)
        .filter_map(|perm| {
            let (x1, y1) = perm[0];
            let (x2, y2) = perm[1];

            let distance_x = x2 - x1;
            let distance_y = y2 - y1;

            let t1 = &(x1 - distance_y, y1 + distance_x);
            let t2 = &(x2 - distance_y, y2 + distance_x);

            return if set.contains(t1) && set.contains(t2) {
                let result = vec![perm[0].clone(), perm[1].clone(), t1.clone(), t2.clone()];

                Some(result.into_iter().sorted().collect_vec())
            } else {
                None
            };
        })
        .unique()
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
