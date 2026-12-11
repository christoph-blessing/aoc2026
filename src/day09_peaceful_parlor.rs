use std::fmt::Display;

use crate::Solvable;

#[derive(Debug, Clone, Copy)]
struct Openings {
    left: bool,
    up: bool,
    right: bool,
    down: bool,
}

impl TryFrom<char> for Openings {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let openings = match value {
            '#' => Self {
                left: false,
                up: false,
                right: false,
                down: false,
            },
            '.' => Self {
                left: true,
                up: true,
                right: true,
                down: true,
            },
            '|' => Self {
                left: false,
                up: true,
                right: false,
                down: true,
            },
            '-' => Self {
                left: true,
                up: false,
                right: true,
                down: false,
            },
            'F' => Self {
                left: false,
                up: false,
                right: true,
                down: true,
            },
            '7' => Self {
                left: true,
                up: false,
                right: false,
                down: true,
            },
            'L' => Self {
                left: false,
                up: true,
                right: true,
                down: false,
            },
            'J' => Self {
                left: true,
                up: true,
                right: false,
                down: false,
            },
            _ => return Err(format!("unknown openings {}", value)),
        };
        Ok(openings)
    }
}

impl Display for Openings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match (self.left, self.up, self.right, self.down) {
            (false, false, false, false) => '#',
            (true, true, true, true) => '.',
            (false, true, false, true) => '|',
            (true, false, true, false) => '-',
            (false, false, true, true) => 'F',
            (true, false, false, true) => '7',
            (false, true, true, false) => 'L',
            (true, true, false, false) => 'J',
            _ => '?',
        };
        write!(f, "{}", char)
    }
}

#[derive(Debug, Clone, Copy)]
struct Trace(Openings);

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<char> for Trace {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let openings = Openings::try_from(value)?;
        Ok(Self(openings))
    }
}

impl Trace {
    fn from_openings(openings: Openings) -> Option<Self> {
        if [openings.left, openings.up, openings.right, openings.down]
            .iter()
            .filter(|&&b| b)
            .count()
            == 2
        {
            Some(Self(openings))
        } else {
            None
        }
    }
    fn outgoing_connections(&self) -> Openings {
        self.0
    }

    fn base_print_time(&self) -> Result<usize, String> {
        let openings = self.0;
        match (openings.left, openings.up, openings.right, openings.down) {
            (false, true, false, true) => Ok(2),
            (true, false, true, false) => Ok(3),
            (false, false, true, true) => Ok(5),
            (true, false, false, true) => Ok(7),
            (false, true, true, false) => Ok(11),
            (true, true, false, false) => Ok(13),
            _ => Err("unknown print time".to_string()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Occupied {
    Obstruction(Openings),
    Trace(Trace),
}

impl Display for Occupied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstruction(openings) => write!(f, "{openings}"),
            Self::Trace(trace) => write!(f, "{trace}"),
        }
    }
}

impl TryFrom<char> for Occupied {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let occupied = match value {
            '#' => Self::Obstruction(Openings::try_from(value)?),
            _ => Self::Trace(Trace::try_from(value)?),
        };
        Ok(occupied)
    }
}

#[derive(Debug, Clone, Copy)]
enum Slot {
    Free(Openings),
    Occupied(Occupied),
}

impl Display for Slot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Free(openings) => write!(f, "{openings}"),
            Self::Occupied(occupied) => write!(f, "{occupied}"),
        }
    }
}

impl TryFrom<char> for Slot {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let slot = match value {
            '.' => Self::Free(Openings::try_from(value)?),
            _ => Self::Occupied(Occupied::try_from(value)?),
        };
        Ok(slot)
    }
}

impl Slot {
    fn from_trace(trace: Trace) -> Self {
        Self::Occupied(Occupied::Trace(trace))
    }

    fn outgoing_connections(&self) -> Openings {
        match self {
            Self::Free(_) | Self::Occupied(Occupied::Obstruction(_)) => Openings {
                left: false,
                up: false,
                right: false,
                down: false,
            },
            Self::Occupied(Occupied::Trace(trace)) => trace.outgoing_connections(),
        }
    }

    fn unblocked_directions(&self) -> Openings {
        match self {
            Self::Free(openings) => *openings,
            Self::Occupied(_) => Openings {
                left: false,
                up: false,
                right: false,
                down: false,
            },
        }
    }

    fn is_free(&self) -> bool {
        matches!(self, Self::Free(_))
    }

    fn get_trace(&self) -> Option<Trace> {
        match self {
            Self::Occupied(Occupied::Trace(trace)) => Some(*trace),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Pos {
    row: usize,
    col: usize,
}

#[derive(Debug)]
struct Mainboard {
    slots: Vec<Vec<Slot>>,
    n_rows: usize,
    n_cols: usize,
}

impl TryFrom<&str> for Mainboard {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let slots = value
            .split("\n")
            .map(|row| {
                row.chars()
                    .map(Slot::try_from)
                    .collect::<Result<Vec<_>, String>>()
            })
            .collect::<Result<Vec<_>, String>>()?;
        let n_rows = slots.len();
        let n_cols = slots[0].len();
        Ok(Self {
            slots,
            n_rows,
            n_cols,
        })
    }
}

impl Mainboard {
    fn iter(&self) -> impl Iterator<Item = (Pos, &Slot)> {
        self.slots.iter().enumerate().flat_map(|(i_row, row)| {
            row.iter().enumerate().map(move |(i_col, slot)| {
                (
                    Pos {
                        row: i_row,
                        col: i_col,
                    },
                    slot,
                )
            })
        })
    }

    fn left(&self, pos: Pos) -> Option<Pos> {
        pos.col.checked_sub(1).map(|col| Pos { row: pos.row, col })
    }

    fn up(&self, pos: Pos) -> Option<Pos> {
        pos.row.checked_sub(1).map(|row| Pos { row, col: pos.col })
    }

    fn right(&self, pos: Pos) -> Option<Pos> {
        let col = pos.col + 1;
        if col == self.n_cols {
            return None;
        }
        Some(Pos { row: pos.row, col })
    }

    fn down(&self, pos: Pos) -> Option<Pos> {
        let row = pos.row + 1;
        if row == self.n_rows {
            return None;
        }
        Some(Pos { row, col: pos.col })
    }

    fn get(&self, pos: Pos) -> Slot {
        self.slots[pos.row][pos.col]
    }

    fn connects_to(&self, pos: Pos) -> Openings {
        let (mut left, mut up, mut right, mut down) = (false, false, false, false);
        if let Some(left_neighbor) = self.left(pos) {
            left = self.get(left_neighbor).outgoing_connections().right
        }
        if let Some(up_neigbor) = self.up(pos) {
            up = self.get(up_neigbor).outgoing_connections().down
        }
        if let Some(right_neighbor) = self.right(pos) {
            right = self.get(right_neighbor).outgoing_connections().left
        }
        if let Some(down_neighbor) = self.down(pos) {
            down = self.get(down_neighbor).outgoing_connections().up
        }
        Openings {
            left,
            up,
            right,
            down,
        }
    }

    fn opens_to(&self, pos: Pos) -> Openings {
        let Openings {
            mut left,
            mut up,
            mut right,
            mut down,
        } = self.connects_to(pos);
        if !left && let Some(left_neighbor) = self.left(pos) {
            left = self.get(left_neighbor).unblocked_directions().right
        }
        if !up && let Some(up_neighbor) = self.up(pos) {
            up = self.get(up_neighbor).unblocked_directions().down
        }
        if !right && let Some(right_neighbor) = self.right(pos) {
            right = self.get(right_neighbor).unblocked_directions().left
        }
        if !down && let Some(down_neighbor) = self.down(pos) {
            down = self.get(down_neighbor).unblocked_directions().up
        }
        Openings {
            left,
            up,
            right,
            down,
        }
    }

    fn insert_trace(&mut self, pos: Pos, trace: Trace) {
        self.slots[pos.row][pos.col] = Slot::from_trace(trace)
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .slots
            .iter()
            .map(|row| row.iter().map(|slot| slot.to_string()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{out}")
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut mainboard = Mainboard::try_from(input)?;
        let mut changed = true;
        while changed {
            let mut updates = Vec::new();
            for (pos, _) in mainboard.iter().filter(|(_, slot)| slot.is_free()) {
                if let Some(trace) = Trace::from_openings(mainboard.connects_to(pos)) {
                    updates.push((pos, trace));
                }
                if let Some(trace) = Trace::from_openings(mainboard.opens_to(pos)) {
                    updates.push((pos, trace));
                }
            }
            if updates.is_empty() {
                changed = false;
            }
            for (pos, trace) in updates {
                mainboard.insert_trace(pos, trace);
            }
        }
        let mut print_time = 0;
        for (pos, trace) in mainboard
            .iter()
            .filter_map(|(pos, slot)| slot.get_trace().map(|trace| (pos, trace)))
        {
            let position_factor = 1 + pos.row + pos.col * 1000;
            print_time += position_factor * trace.base_print_time()?;
        }
        Ok(format!("{print_time}"))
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
        let input = std::fs::read_to_string("inputs/day09/input.txt").unwrap();
        let answer = std::fs::read_to_string("inputs/day09/part1.txt").unwrap();
        let puzzle = Puzzle {};
        assert_eq!(puzzle.first(input.trim()), Ok(answer.trim().to_string()))
    }
}
