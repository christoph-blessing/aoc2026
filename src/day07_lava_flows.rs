use std::{collections::HashMap, fmt::Display, num::TryFromIntError};

use crate::Solvable;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Id(String);

impl Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: isize,
    y: isize,
}

impl TryFrom<&str> for Point {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = value.split(",").collect();
        match parts.as_slice() {
            [x, y] => Ok(Self {
                x: x.parse().map_err(|error| {
                    format!("failed to parse x value of point {value}: {error}")
                })?,
                y: y.parse().map_err(|error| {
                    format!("failed to parse y value of point {value}: {error}")
                })?,
            }),
            _ => Err(format!("failed to parse point from {value}")),
        }
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

struct Instruction {
    id: Id,
    kind: InstructionKind,
}

impl TryFrom<&str> for Instruction {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let id = Id(value
            .split(" ")
            .next()
            .ok_or(format!("failed to parse instruction id from {value}"))?
            .to_string());
        let kind = InstructionKind::try_from(value)?;
        Ok(Self { id, kind })
    }
}

enum InstructionKind {
    Fixed(Point),
    Relative { from: Id, point: Point },
    Between((Id, Id)),
}

impl TryFrom<&str> for InstructionKind {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = value.split(" ").collect();
        match parts.as_slice() {
            [_, "is", "at", point] => Ok(Self::Fixed(Point::try_from(*point)?)),
            [_, "is", point, "from", from] => Ok(Self::Relative {
                from: Id(from.to_string()),
                point: Point::try_from(*point)?,
            }),
            [_, "is", "between", a, "and", b] => {
                Ok(Self::Between((Id(a.to_string()), Id(b.to_string()))))
            }
            _ => Err(format!("failed to parse instruction from {value}")),
        }
    }
}

enum Location {
    Fixed(Point),
    Relative { from: Box<Location>, point: Point },
    Between((Box<Location>, Box<Location>)),
}

impl Location {
    fn new(instructions: &HashMap<Id, Instruction>, id: &Id) -> Result<Self, String> {
        let location = match instructions
            .get(id)
            .ok_or(format!("unknown instruction {id}"))?
            .kind
        {
            InstructionKind::Fixed(ref point) => Location::Fixed(*point),
            InstructionKind::Relative { ref from, point } => Location::Relative {
                from: Box::new(Self::new(instructions, from)?),
                point,
            },
            InstructionKind::Between((ref a, ref b)) => Location::Between((
                Box::new(Self::new(instructions, a)?),
                Box::new(Self::new(instructions, b)?),
            )),
        };
        Ok(location)
    }

    fn point(&self) -> Result<Point, TryFromIntError> {
        let point = match self {
            Location::Fixed(point) => *point,
            Location::Relative { from, point } => {
                let from_point = from.point()?;
                Point {
                    x: from_point.x + point.x,
                    y: from_point.y + point.y,
                }
            }
            Location::Between((a, b)) => {
                let a_point = a.point()?;
                let b_point = b.point()?;
                Point {
                    x: (a_point.x + b_point.x) / 2,
                    y: (a_point.y + b_point.y) / 2,
                }
            }
        };
        Ok(point)
    }
}

fn parse_instructions(input: &str) -> Result<HashMap<Id, Instruction>, String> {
    input
        .split("\n")
        .map(Instruction::try_from)
        .map(|result| result.map(|instruction| (instruction.id.clone(), instruction)))
        .collect::<Result<HashMap<Id, Instruction>, String>>()
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let instructions = parse_instructions(input)?;
        let shovel = Location::new(&instructions, &Id("SHOVEL".to_string()))?;
        shovel
            .point()
            .map(|point| point.to_string())
            .map_err(|error| format!("failed to compute shovel point: {error}"))
    }

    fn second(&self, _input: &str) -> Result<String, String> {
        todo!()
    }
}
