use itertools::Itertools;

pub fn part1(input: &str) -> String {
    input
        .lines()
        .filter_map(|l| l.parse::<u32>().ok())
        .counts()
        .into_iter()
        .k_largest_by_key(3, |(_, v)| *v)
        .map(|(k, _)| k)
        .product::<u32>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    input
        .lines()
        .filter_map(|l| l.parse::<u32>().ok())
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |(_, v)| *v)
        .map(|(k, _)| k)
        .product::<u32>()
        .to_string()
}

pub fn run(input: &str) -> (String, String) {
    (part1(input), part2(input))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const INPUT: &str = indoc! {"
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
            76
        "};


    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), "186276");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), "193050");
    }
}
