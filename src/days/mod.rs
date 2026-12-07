mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

pub fn run_day(day: u32, part: u32, input: &str) -> Option<String> {
    match (day, part) {
        (1, 1) => Some(day1::part1(input)),
        (1, 2) => Some(day1::part2(input)),
        (2, 1) => Some(day2::part1(input)),
        (2, 2) => Some(day2::part2(input)),
        (3, 1) => Some(day3::part1(input)),
        (3, 2) => Some(day3::part2(input)),
        (4, 1) => Some(day4::part1(input)),
        (4, 2) => Some(day4::part2(input)),
        (5, 1) => Some(day5::part1(input)),
        (5, 2) => Some(day5::part2(input)),
        (6, 1) => Some(day6::part1(input)),
        (6, 2) => Some(day6::part2(input)),
        _ => None,
    }
}
