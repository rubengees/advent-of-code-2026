use crate::days::run_day;
use anyhow::{Context, anyhow};
use std::time::Instant;
use std::{env, fs};

mod days;

fn main() -> Result<(), anyhow::Error> {
    let args: Vec<String> = env::args().collect();

    let day = args
        .get(1)
        .ok_or(anyhow!("Please provide a day number as an argument"))?
        .parse::<u32>()
        .context("Day argument must be a valid number")?;

    let contents = fs::read_to_string("input.txt").context("Failed to read input.txt")?;
    let contents = contents.trim();

    for part in 1..=2 {
        let start_time = Instant::now();
        let result = run_day(day, part, contents);
        let elapsed = start_time.elapsed();

        match result {
            Some(result) => println!("Part {part}: {result} ({:.2?})", elapsed),
            None => println!("Part {part}: Not implemented"),
        }
    }

    Ok(())
}
