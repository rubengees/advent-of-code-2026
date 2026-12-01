mod day1;

pub fn run_day(day: i32, input: &str) -> Option<(String, String)> {
    match day {
        1 => Some(day1::run(input)),
        _ => None,
    }
}
