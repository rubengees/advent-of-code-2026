pub fn part1(input: &str) -> String {
    input
        .lines()
        .map(find_shortest_repeat)
        .sum::<usize>()
        .to_string()
}

fn find_shortest_repeat(line: &str) -> usize {
    for i in 1..line.len() {
        let mut part = line.as_bytes().to_owned();
        let mut chunks = line.as_bytes()[i..].chunks(i);

        let matches = chunks.all(|chunk| {
            for (chunk_i, &chunk_char) in chunk.iter().enumerate() {
                if chunk_char == b'?' {
                    continue;
                }

                let part_char = *part.get(chunk_i).unwrap();

                if part_char == b'?' {
                    part[chunk_i] = chunk_char;
                } else if part_char != chunk_char {
                    return false;
                }
            }

            return true;
        });

        if matches {
            return i;
        }
    }

    line.len()
}

pub fn part2(input: &str) -> String {
    part1(&input.split_whitespace().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_part1() {
        assert_eq!(part1("rgbrgbrgbr"), "3");
        assert_eq!(part1("?rv"), "2");
        assert_eq!(part1("o??v???y"), "5");
        assert_eq!(part1("??bg?v??"), "4");
        assert_eq!(part1("??b?????"), "1");
        assert_eq!(part1("???"), "1");
    }

    #[test]
    fn test_part2() {
        let input = indoc! {"
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "};

        assert_eq!(part2(input), "16");
    }
}
