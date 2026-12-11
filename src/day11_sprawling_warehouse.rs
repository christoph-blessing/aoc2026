use std::fmt::Display;

use crate::Solvable;

enum InstructionKind {
    Add(isize),
    Sub(isize),
}

impl InstructionKind {
    fn run(&self, acc: isize) -> Result<isize, String> {
        match self {
            Self::Add(x) => acc.checked_add(*x),
            Self::Sub(x) => x.checked_sub(acc),
        }
        .ok_or(format!(
            "failed to run instruction {self} with acc {acc}: overflow"
        ))
    }
}

impl Display for InstructionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Add(x) => write!(f, "(acc + {x})"),
            Self::Sub(x) => write!(f, "({x} - acc)"),
        }
    }
}

impl TryFrom<&str> for InstructionKind {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts = value.split(" ").collect::<Vec<_>>();
        let kind = match parts.as_slice() {
            ["acc", "=", "acc", "+", x] => Self::Add(parse_number(x)?),
            ["acc", "=", x, "-", "acc"] => Self::Sub(parse_number(x)?),
            _ => return Err(format!("failed to parse instruction kind from {value}")),
        };
        Ok(kind)
    }
}

enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}

impl Condition {
    fn check(&self, acc: isize) -> bool {
        match self {
            Self::LessThan(y) => acc < *y,
            Self::GreaterThan(y) => acc > *y,
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LessThan(y) => write!(f, "(acc < {y})"),
            Self::GreaterThan(y) => write!(f, "(acc > {y})"),
        }
    }
}

fn parse_number(raw: &str) -> Result<isize, String> {
    raw.parse()
        .map_err(|error| format!("falied to parse number from {raw}: {error}"))
}

impl TryFrom<&str> for Condition {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts = value.split(" ").collect::<Vec<_>>();
        let condition = match parts.as_slice() {
            ["acc", "<", y] => Self::LessThan(parse_number(y)?),
            ["acc", ">", y] => Self::GreaterThan(parse_number(y)?),
            _ => return Err(format!("failed to parse condition from {value}")),
        };
        Ok(condition)
    }
}

struct Instruction {
    kind: InstructionKind,
    condition: Option<Condition>,
}

impl Instruction {
    fn run(&self, acc: isize) -> Result<isize, String> {
        if let Some(condition) = &self.condition
            && !condition.check(acc)
        {
            return Ok(acc);
        }
        self.kind.run(acc)
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out;
        if let Some(condition) = &self.condition {
            out = format!("{} if {}", self.kind, condition);
        } else {
            out = format!("{}", self.kind);
        }
        write!(f, "{out}")
    }
}

impl TryFrom<&str> for Instruction {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts = value.split(" if ").collect::<Vec<_>>();
        let (kind, condition) = match parts.as_slice() {
            [raw_kind] => (InstructionKind::try_from(*raw_kind)?, None),
            [raw_kind, raw_condition] => (
                InstructionKind::try_from(*raw_kind)?,
                Some(Condition::try_from(*raw_condition)?),
            ),
            _ => return Err(format!("failed to parse instruction from {value}")),
        };
        Ok(Self { kind, condition })
    }
}

struct Software(Vec<Instruction>);

impl Software {
    fn run(&self, mut acc: isize) -> Result<isize, String> {
        for instruction in self.0.iter() {
            acc = instruction.run(acc)?;
        }
        Ok(acc)
    }
}

impl Display for Software {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .0
            .iter()
            .map(|instruction| instruction.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{out}")
    }
}

impl TryFrom<&str> for Software {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(Self(
            value
                .split("\n")
                .map(Instruction::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let software = Software::try_from(input)?;
        let mut acc = 2026;
        acc = software.run(acc)?;
        Ok(acc.to_string())
    }

    fn second(&self, _input: &str) -> Result<String, String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {

    use super::{Puzzle, Solvable};

    #[test]
    fn part1_answer_is_correct() {
        let input = std::fs::read_to_string("inputs/day11/input.txt").unwrap();
        let answer = std::fs::read_to_string("inputs/day11/part1.txt").unwrap();
        let puzzle = Puzzle {};
        assert_eq!(puzzle.first(input.trim()), Ok(answer.trim().to_string()));
    }
}
