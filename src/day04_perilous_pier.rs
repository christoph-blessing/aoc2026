use std::{collections::HashSet, fmt::Display};

use crate::Solvable;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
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

impl Color {
    fn as_char(&self) -> char {
        match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Bar {
    Legible(Color),
    Illegible,
}

impl TryFrom<char> for Bar {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(Self::Illegible),
            _ => Ok(Self::Legible(Color::try_from(value)?)),
        }
    }
}

impl Bar {
    fn as_char(&self) -> char {
        match self {
            Self::Legible(color) => color.as_char(),
            Self::Illegible => '?',
        }
    }
}

#[derive(Debug, Clone)]
struct Barcode {
    bars: Vec<Bar>,
}

impl TryFrom<&str> for Barcode {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let bars = value
            .chars()
            .map(Bar::try_from)
            .collect::<Result<_, String>>()?;
        Ok(Self { bars })
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .bars
            .iter()
            .map(|bar| bar.as_char())
            .collect::<String>();
        write!(f, "{out}")
    }
}

impl FromIterator<Bar> for Barcode {
    fn from_iter<T: IntoIterator<Item = Bar>>(iter: T) -> Self {
        let bars = iter.into_iter().collect();
        Self { bars }
    }
}

impl Barcode {
    fn instruction_count(&self) -> usize {
        let mut count = 1;
        while count < self.bars.len() {
            if (0..count)
                .map(|skip| {
                    self.bars
                        .iter()
                        .skip(skip)
                        .step_by(count)
                        .copied()
                        .collect::<Barcode>()
                })
                .all(|barcode| {
                    let unique: HashSet<_> = barcode.bars.iter().collect();
                    unique.len() == 1 || (unique.len() == 2 && unique.contains(&Bar::Illegible))
                })
            {
                break;
            } else {
                count += 1;
            };
        }
        count
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<i64, String> {
        let instruction_count: Result<usize, String> = input
            .split('\n')
            .map(|raw| Barcode::try_from(raw).map(|barcode| barcode.instruction_count()))
            .sum();
        instruction_count.and_then(|count| {
            i64::try_from(count).map_err(|error| format!("failed to convert to i64: {error}"))
        })
    }

    fn second(&self, input: &str) -> Result<i64, String> {
        Ok(Barcode::try_from(input.replace("\n", "").as_str())?.instruction_count() as i64)
    }
}
