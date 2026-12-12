use std::fmt::Display;

use crate::Solvable;

enum Trace {
    UpDown,
    LeftRight,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl TryFrom<char> for Trace {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let trace = match value {
            '|' => Self::UpDown,
            '-' => Self::LeftRight,
            'F' => Self::DownRight,
            '7' => Self::DownLeft,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            _ => return Err(format!("failed to parse trace from {value}")),
        };
        Ok(trace)
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match self {
            Self::UpDown => '|',
            Self::LeftRight => '-',
            Self::DownRight => 'F',
            Self::DownLeft => '7',
            Self::UpRight => 'L',
            Self::UpLeft => 'J',
        };
        write!(f, "{out}")
    }
}

impl Trace {
    fn print_time(&self) -> usize {
        match self {
            Self::UpDown => 2,
            Self::LeftRight => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }
}

enum Tile {
    Obstruction,
    Damaged,
    Trace(Trace),
}

impl TryFrom<char> for Tile {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let tile = match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            other => Self::Trace(Trace::try_from(other)?),
        };
        Ok(tile)
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match self {
            Self::Obstruction => "#",
            Self::Damaged => ".",
            Self::Trace(trace) => &trace.to_string(),
        };
        write!(f, "{out}")
    }
}

impl Tile {
    fn print_time(&self) -> usize {
        match self {
            Self::Obstruction | Self::Damaged => 0,
            Self::Trace(trace) => trace.print_time(),
        }
    }

    fn is_damaged(&self) -> bool {
        matches!(self, Self::Damaged)
    }
}

#[derive(Debug, Clone, Copy)]
struct Position {
    row: usize,
    col: usize,
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.row, self.col)
    }
}

enum Direction {
    Left,
    Up,
    Right,
    Down,
}

struct Mainboard {
    tiles: Vec<Vec<Tile>>,
    n_rows: usize,
    n_cols: usize,
}

impl TryFrom<&str> for Mainboard {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let tiles = value
            .split("\n")
            .map(|row| {
                row.chars()
                    .map(Tile::try_from)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, String>>()?;
        let n_rows = tiles.len();
        let n_cols = tiles
            .first()
            .ok_or(format!("failed to parse mainboard from {value}: empty"))?
            .len();
        Ok(Self {
            tiles,
            n_rows,
            n_cols,
        })
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .tiles
            .iter()
            .map(|row| row.iter().map(|tile| tile.to_string()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{out}")
    }
}

impl Mainboard {
    fn print_time(&self) -> usize {
        self.tiles
            .iter()
            .enumerate()
            .flat_map(|(row, row_tiles)| {
                row_tiles.iter().enumerate().map(move |(col, tile)| {
                    let position_factor = 1 + row + col;
                    tile.print_time() * position_factor
                })
            })
            .sum()
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = Slot> {
        self.tiles
            .iter_mut()
            .enumerate()
            .flat_map(|(row, row_tiles)| {
                row_tiles.iter_mut().enumerate().map(move |(col, tile)| {
                    let pos = Position { row, col };
                    Slot { pos, tile }
                })
            })
    }

    fn slot(&mut self, pos: Position) -> Option<Slot> {
        let tile = self
            .tiles
            .get_mut(pos.row)
            .and_then(|row| row.get_mut(pos.col))?;
        Some(Slot { pos, tile })
    }

    fn get(&self, pos: Position) -> Option<&Tile> {
        self.tiles.get(pos.row).and_then(|row| row.get(pos.col))
    }

    fn neighbor(&self, pos: Position, dir: Direction) -> Option<&Tile> {
        let out_of_bounds = match (&dir, pos) {
            (Direction::Left, Position { col, .. }) => col == 0,
            (Direction::Up, Position { row, .. }) => row == 0,
            (Direction::Right, Position { col, .. }) => col + 1 == self.n_cols,
            (Direction::Down, Position { row, .. }) => row + 1 == self.n_rows,
        };
        if out_of_bounds {
            return None;
        }
        let neighbor_pos = match dir {
            Direction::Left => Position {
                row: pos.row,
                col: pos.col - 1,
            },
            Direction::Up => Position {
                row: pos.row - 1,
                col: pos.col,
            },
            Direction::Right => Position {
                row: pos.row,
                col: pos.col + 1,
            },
            Direction::Down => Position {
                row: pos.row + 1,
                col: pos.col,
            },
        };
        self.get(neighbor_pos)
    }
}

struct Slot<'a> {
    pos: Position,
    tile: &'a mut Tile,
}

impl Display for Slot<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}", self.tile, self.pos)
    }
}

impl Slot<'_> {
    fn is_damaged(&self) -> bool {
        self.tile.is_damaged()
    }
}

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
struct LegacyTrace(Openings);

impl Display for LegacyTrace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<char> for LegacyTrace {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let openings = Openings::try_from(value)?;
        Ok(Self(openings))
    }
}

impl LegacyTrace {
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
    Trace(LegacyTrace),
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
            _ => Self::Trace(LegacyTrace::try_from(value)?),
        };
        Ok(occupied)
    }
}

#[derive(Debug, Clone, Copy)]
enum LegacySlot {
    Free(Openings),
    Occupied(Occupied),
}

impl Display for LegacySlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Free(openings) => write!(f, "{openings}"),
            Self::Occupied(occupied) => write!(f, "{occupied}"),
        }
    }
}

impl TryFrom<char> for LegacySlot {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let slot = match value {
            '.' => Self::Free(Openings::try_from(value)?),
            _ => Self::Occupied(Occupied::try_from(value)?),
        };
        Ok(slot)
    }
}

impl LegacySlot {
    fn from_trace(trace: LegacyTrace) -> Self {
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

    fn get_trace(&self) -> Option<LegacyTrace> {
        match self {
            Self::Occupied(Occupied::Trace(trace)) => Some(*trace),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct LegacyPos {
    row: usize,
    col: usize,
}

#[derive(Debug)]
struct LegacyMainboard {
    slots: Vec<Vec<LegacySlot>>,
    n_rows: usize,
    n_cols: usize,
}

impl TryFrom<&str> for LegacyMainboard {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let slots = value
            .split("\n")
            .map(|row| {
                row.chars()
                    .map(LegacySlot::try_from)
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

impl LegacyMainboard {
    fn iter(&self) -> impl Iterator<Item = (LegacyPos, &LegacySlot)> {
        self.slots.iter().enumerate().flat_map(|(i_row, row)| {
            row.iter().enumerate().map(move |(i_col, slot)| {
                (
                    LegacyPos {
                        row: i_row,
                        col: i_col,
                    },
                    slot,
                )
            })
        })
    }

    fn left(&self, pos: LegacyPos) -> Option<LegacyPos> {
        pos.col
            .checked_sub(1)
            .map(|col| LegacyPos { row: pos.row, col })
    }

    fn up(&self, pos: LegacyPos) -> Option<LegacyPos> {
        pos.row
            .checked_sub(1)
            .map(|row| LegacyPos { row, col: pos.col })
    }

    fn right(&self, pos: LegacyPos) -> Option<LegacyPos> {
        let col = pos.col + 1;
        if col == self.n_cols {
            return None;
        }
        Some(LegacyPos { row: pos.row, col })
    }

    fn down(&self, pos: LegacyPos) -> Option<LegacyPos> {
        let row = pos.row + 1;
        if row == self.n_rows {
            return None;
        }
        Some(LegacyPos { row, col: pos.col })
    }

    fn get(&self, pos: LegacyPos) -> LegacySlot {
        self.slots[pos.row][pos.col]
    }

    fn connects_to(&self, pos: LegacyPos) -> Openings {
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

    fn opens_to(&self, pos: LegacyPos) -> Openings {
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

    fn insert_trace(&mut self, pos: LegacyPos, trace: LegacyTrace) {
        self.slots[pos.row][pos.col] = LegacySlot::from_trace(trace)
    }
}

impl Display for LegacyMainboard {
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
        let pos = Position { row: 1, col: 0 };
        println!("{mainboard}");
        if let Some(neighbor) = mainboard.neighbor(pos, Direction::Down) {
            println!("{neighbor}")
        }
        // for slot in mainboard.iter_mut().filter(|slot| slot.is_damaged()) {
        //     println!("{slot}");
        // }
        Ok("hello".to_string())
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
