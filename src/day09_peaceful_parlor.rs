use std::fmt::Display;

use crate::Solvable;

#[derive(Default)]
struct Connections {
    left: bool,
    up: bool,
    right: bool,
    down: bool,
}

impl From<&[Direction]> for Connections {
    fn from(value: &[Direction]) -> Self {
        let mut connection = Connections::default();
        for dir in value {
            match dir {
                Direction::Left => connection.left = true,
                Direction::Up => connection.up = true,
                Direction::Right => connection.right = true,
                Direction::Down => connection.down = true,
            }
        }
        connection
    }
}

#[derive(Debug, Clone, Copy)]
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

    fn connects_to(&self, dir: Direction) -> bool {
        match (self, dir) {
            (Self::UpDown, Direction::Left) => false,
            (Self::UpDown, Direction::Up) => true,
            (Self::UpDown, Direction::Right) => false,
            (Self::UpDown, Direction::Down) => true,

            (Self::LeftRight, Direction::Left) => true,
            (Self::LeftRight, Direction::Up) => false,
            (Self::LeftRight, Direction::Right) => true,
            (Self::LeftRight, Direction::Down) => false,

            (Self::DownRight, Direction::Left) => false,
            (Self::DownRight, Direction::Up) => false,
            (Self::DownRight, Direction::Right) => true,
            (Self::DownRight, Direction::Down) => true,

            (Self::DownLeft, Direction::Left) => true,
            (Self::DownLeft, Direction::Up) => false,
            (Self::DownLeft, Direction::Right) => false,
            (Self::DownLeft, Direction::Down) => true,

            (Self::UpRight, Direction::Left) => false,
            (Self::UpRight, Direction::Up) => true,
            (Self::UpRight, Direction::Right) => true,
            (Self::UpRight, Direction::Down) => false,

            (Self::UpLeft, Direction::Left) => true,
            (Self::UpLeft, Direction::Up) => true,
            (Self::UpLeft, Direction::Right) => false,
            (Self::UpLeft, Direction::Down) => false,
        }
    }

    fn from_conns(conns: Connections) -> Option<Self> {
        let trace = match (conns.left, conns.up, conns.right, conns.down) {
            (false, true, false, true) => Self::UpDown,
            (true, false, true, false) => Self::LeftRight,
            (false, false, true, true) => Self::DownRight,
            (true, false, false, true) => Self::DownLeft,
            (false, true, true, false) => Self::UpRight,
            (true, true, false, false) => Self::UpLeft,
            _ => return None,
        };
        Some(trace)
    }
}

#[derive(Debug, Clone, Copy)]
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

impl From<Trace> for Tile {
    fn from(value: Trace) -> Self {
        Self::Trace(value)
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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Direction {
    const ALL: &[Direction] = &[Self::Left, Self::Up, Self::Right, Self::Down];
    fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
        }
    }
}

enum Neighbor {
    Edge,
    Obstruction,
    Damaged,
    Trace(Trace),
}

impl From<Tile> for Neighbor {
    fn from(value: Tile) -> Self {
        match value {
            Tile::Obstruction => Self::Obstruction,
            Tile::Damaged => Self::Damaged,
            Tile::Trace(trace) => Self::Trace(trace),
        }
    }
}

impl Neighbor {
    fn connects_to(&self, dir: Direction) -> bool {
        match self {
            Self::Edge | Self::Obstruction | Self::Damaged => false,
            Self::Trace(trace) => trace.connects_to(dir),
        }
    }

    fn opens_to(&self, dir: Direction) -> bool {
        match self {
            Self::Edge | Self::Obstruction => false,
            Self::Damaged => true,
            Self::Trace(trace) => trace.connects_to(dir),
        }
    }
}

#[derive(Clone)]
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
                    let position_factor = 1 + row + col * 1000;
                    tile.print_time() * position_factor
                })
            })
            .sum()
    }

    fn iter_pos(&self) -> impl Iterator<Item = Position> {
        (0..self.n_rows).flat_map(|row| (0..self.n_cols).map(move |col| Position { row, col }))
    }

    fn get(&self, pos: Position) -> Option<&Tile> {
        self.tiles.get(pos.row).and_then(|row| row.get(pos.col))
    }

    fn replace(&mut self, pos: Position, new: Tile) -> Option<Tile> {
        let row = self.tiles.get_mut(pos.row)?;
        let slot = row.get_mut(pos.col)?;
        let previous = *slot;
        *slot = new;
        Some(previous)
    }

    fn neighbor(&self, pos: Position, dir: Direction) -> Neighbor {
        let out_of_bounds = match (&dir, pos) {
            (Direction::Left, Position { col, .. }) => col == 0,
            (Direction::Up, Position { row, .. }) => row == 0,
            (Direction::Right, Position { col, .. }) => col + 1 == self.n_cols,
            (Direction::Down, Position { row, .. }) => row + 1 == self.n_rows,
        };
        if out_of_bounds {
            return Neighbor::Edge;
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
        match self.get(neighbor_pos) {
            Some(neighbor_tile) => Neighbor::from(*neighbor_tile),
            None => Neighbor::Edge,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut mainboard = Mainboard::try_from(input)?;
        let positions = mainboard.iter_pos().collect::<Vec<_>>();
        let mut changed = true;
        while changed {
            changed = false;
            for pos in positions.iter() {
                let tile = mainboard
                    .get(*pos)
                    .ok_or(format!("failed to get tile at {pos}"))?;
                if !tile.is_damaged() {
                    continue;
                }
                let neighbors = Direction::ALL
                    .iter()
                    .map(|dir| (dir, mainboard.neighbor(*pos, *dir)))
                    .collect::<Vec<_>>();
                let connections = neighbors
                    .iter()
                    .filter_map(|&(dir, ref neighbor)| {
                        neighbor.connects_to(dir.opposite()).then_some(*dir)
                    })
                    .collect::<Vec<_>>();
                if let Some(trace) = Trace::from_conns(connections.as_slice().into()) {
                    mainboard
                        .replace(*pos, trace.into())
                        .ok_or(format!("failed to replace tile at {pos}"))?;
                    changed = true;
                    continue;
                };
                let openings = neighbors
                    .iter()
                    .filter_map(|&(dir, ref neighbor)| {
                        neighbor.opens_to(dir.opposite()).then_some(*dir)
                    })
                    .collect::<Vec<_>>();
                if let Some(trace) = Trace::from_conns(openings.as_slice().into()) {
                    mainboard
                        .replace(*pos, trace.into())
                        .ok_or(format!("failed to replace tile at {pos}"))?;
                    changed = true
                }
            }
        }
        Ok(mainboard.print_time().to_string())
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
