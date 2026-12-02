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
        .parse::<i32>()
        .context("Day argument must be a valid number")?;

    let contents = fs::read_to_string("input.txt").context("Failed to read input.txt")?;
    let contents = contents.trim();

    let start_time = Instant::now();

    let (part1, part2) =
        run_day(day, contents).ok_or_else(|| anyhow!("Day {day} is not implemented yet"))?;

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    println!("Finished in {:.2?}", start_time.elapsed());

    Ok(())
}
