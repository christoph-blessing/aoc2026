use std::collections::HashMap;

use crate::Solvable;

#[derive(Debug, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("unknown color: {value}")),
        }
    }
}

impl Waypoint {
    fn index(&self) -> i64 {
        match self {
            Self::Red => 1,
            Self::Orange => 2,
            Self::Yellow => 3,
            Self::Green => 4,
            Self::Blue => 5,
            Self::Violet => 6,
        }
    }
}

#[derive(Debug)]
pub struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut position = Waypoint::Red;
        let mut travelled = 0;
        for destination_result in input.chars().map(Waypoint::try_from) {
            let destination = destination_result?;
            if position.index() == destination.index() {
                travelled += 6
            } else if position.index() > destination.index() {
                travelled += (6 - position.index()) + destination.index()
            } else {
                travelled += destination.index() - position.index()
            }
            position = destination;
        }

        Ok(travelled.to_string())
    }

    fn second(&self, input: &str) -> Result<String, String> {
        let mut counts: HashMap<Waypoint, i64> = HashMap::new();
        for waypoint_result in input.chars().map(Waypoint::try_from) {
            let waypoint = waypoint_result?;
            let count = counts.entry(waypoint).or_insert(0);
            *count += 1;
        }
        let mut travelled = 0;
        for (_, count) in counts {
            travelled += (count - 1) * 6 + 5;
        }
        Ok(travelled.to_string())
    }
}
