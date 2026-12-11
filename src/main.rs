mod day01_dusty_shed;
mod day02_fulminating_farmland;
mod day03_foggy_forest;
mod day04_perilous_pier;
mod day05_rhytmic_factory;
mod day06_obscured_airfield;
mod day07_lava_flows;
mod day08_word_pass;
mod day09_peaceful_parlor;
mod day10_icy_expanse;
mod day11_sprawling_warehouse;

use std::{fmt::Display, path::PathBuf};

const USAGE: &str = "usage: aoc <day> {first|second} <input>";

#[derive(Debug, Clone, Copy)]
enum Part {
    First,
    Second,
}

impl TryFrom<String> for Part {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "first" => Ok(Self::First),
            "second" => Ok(Self::Second),
            _ => Err(USAGE),
        }
    }
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::First => write!(f, "first"),
            Self::Second => write!(f, "second"),
        }
    }
}

#[derive(Debug)]
enum Day {
    First(day01_dusty_shed::Puzzle),
    Second(day02_fulminating_farmland::Puzzle),
    Third(day03_foggy_forest::Puzzle),
    Fourth(day04_perilous_pier::Puzzle),
    Fifth(day05_rhytmic_factory::Puzzle),
    Sixth(day06_obscured_airfield::Puzzle),
    Seventh(day07_lava_flows::Puzzle),
    Eighth(day08_word_pass::Puzzle),
    Ninth(day09_peaceful_parlor::Puzzle),
    Tenth(day10_icy_expanse::Puzzle),
    Eleventh(day11_sprawling_warehouse::Puzzle),
}

impl TryFrom<String> for Day {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "1" => Ok(Self::First(day01_dusty_shed::Puzzle {})),
            "2" => Ok(Self::Second(day02_fulminating_farmland::Puzzle {})),
            "3" => Ok(Self::Third(day03_foggy_forest::Puzzle {})),
            "4" => Ok(Self::Fourth(day04_perilous_pier::Puzzle {})),
            "5" => Ok(Self::Fifth(day05_rhytmic_factory::Puzzle {})),
            "6" => Ok(Self::Sixth(day06_obscured_airfield::Puzzle {})),
            "7" => Ok(Self::Seventh(day07_lava_flows::Puzzle {})),
            "8" => Ok(Self::Eighth(day08_word_pass::Puzzle {})),
            "9" => Ok(Self::Ninth(day09_peaceful_parlor::Puzzle {})),
            "10" => Ok(Self::Tenth(day10_icy_expanse::Puzzle {})),
            "11" => Ok(Self::Eleventh(day11_sprawling_warehouse::Puzzle {})),
            _ => Err(USAGE),
        }
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::First(_) => write!(f, "1st"),
            Self::Second(_) => write!(f, "2nd"),
            Self::Third(_) => write!(f, "3rd"),
            Self::Fourth(_) => write!(f, "4th"),
            Self::Fifth(_) => write!(f, "5th"),
            Self::Sixth(_) => write!(f, "6th"),
            Self::Seventh(_) => write!(f, "7th"),
            Self::Eighth(_) => write!(f, "8th"),
            Self::Ninth(_) => write!(f, "9th"),
            Self::Tenth(_) => write!(f, "10th"),
            Self::Eleventh(_) => write!(f, "11th"),
        }
    }
}

struct Args {
    day: Day,
    part: Part,
    input: PathBuf,
}

fn parse_args() -> Result<Args, &'static str> {
    let mut args = std::env::args().skip(1);
    let day = args.next().ok_or(USAGE).and_then(Day::try_from)?;
    let part = args.next().ok_or(USAGE).and_then(Part::try_from)?;
    let input = PathBuf::from(args.next().ok_or(USAGE)?);
    if args.next().is_some() {
        return Err(USAGE);
    }
    Ok(Args { day, part, input })
}

trait Solvable {
    fn first(&self, input: &str) -> Result<String, String>;
    fn second(&self, input: &str) -> Result<String, String>;
    fn solve(&self, part: Part, input: &str) -> Result<String, String> {
        match part {
            Part::First => self.first(input),
            Part::Second => self.second(input),
        }
    }
}

impl Solvable for Day {
    fn first(&self, input: &str) -> Result<String, String> {
        match self {
            Self::First(p) => p.first(input),
            Self::Second(p) => p.first(input),
            Self::Third(p) => p.first(input),
            Self::Fourth(p) => p.first(input),
            Self::Fifth(p) => p.first(input),
            Self::Sixth(p) => p.first(input),
            Self::Seventh(p) => p.first(input),
            Self::Eighth(p) => p.first(input),
            Self::Ninth(p) => p.first(input),
            Self::Tenth(p) => p.first(input),
            Self::Eleventh(p) => p.first(input),
        }
    }

    fn second(&self, input: &str) -> Result<String, String> {
        match self {
            Self::First(p) => p.second(input),
            Self::Second(p) => p.second(input),
            Self::Third(p) => p.second(input),
            Self::Fourth(p) => p.second(input),
            Self::Fifth(p) => p.second(input),
            Self::Sixth(p) => p.second(input),
            Self::Seventh(p) => p.second(input),
            Self::Eighth(p) => p.second(input),
            Self::Ninth(p) => p.second(input),
            Self::Tenth(p) => p.second(input),
            Self::Eleventh(p) => p.second(input),
        }
    }
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    let input = match std::fs::read_to_string(args.input) {
        Ok(input) => input.trim().to_string(),
        Err(error) => {
            eprintln!("failed to read input: {error}");
            std::process::exit(1)
        }
    };
    let answer = match args.day.solve(args.part, &input) {
        Ok(answer) => answer,
        Err(error) => {
            eprintln!(
                "failed to solve the {} part of the {} day: {error}",
                args.part, args.day
            );
            std::process::exit(1);
        }
    };
    println!(
        "the answer for the {} part of the {} day is: {answer}",
        args.part, args.day
    )
}
