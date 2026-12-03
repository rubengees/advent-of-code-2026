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

pub fn part2(_input: &str) -> String {
    "TODO".to_string()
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
        assert_eq!(part2("TODO"), "TODO");
    }
}
