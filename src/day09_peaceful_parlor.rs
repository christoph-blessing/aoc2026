use std::{collections::VecDeque, fmt::Display, iter};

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

impl From<&Trace> for Connections {
    fn from(value: &Trace) -> Self {
        match value {
            Trace::UpDown => Self {
                left: false,
                up: true,
                right: false,
                down: true,
            },
            Trace::LeftRight => Self {
                left: true,
                up: false,
                right: true,
                down: false,
            },
            Trace::DownRight => Self {
                left: false,
                up: false,
                right: true,
                down: true,
            },
            Trace::DownLeft => Self {
                left: true,
                up: false,
                right: false,
                down: true,
            },
            Trace::UpRight => Self {
                left: false,
                up: true,
                right: true,
                down: false,
            },
            Trace::UpLeft => Self {
                left: true,
                up: true,
                right: false,
                down: false,
            },
        }
    }
}

impl Connections {
    fn as_directions(&self) -> Vec<Direction> {
        let mut directions = vec![];
        if self.left {
            directions.push(Direction::Left);
        }
        if self.up {
            directions.push(Direction::Up);
        }
        if self.right {
            directions.push(Direction::Right);
        }
        if self.down {
            directions.push(Direction::Down);
        }
        directions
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

    fn is_trace(&self) -> bool {
        matches!(self, Self::Trace(_))
    }

    fn as_trace(&self) -> Option<&Trace> {
        match self {
            Self::Trace(trace) => Some(trace),
            _ => None,
        }
    }
}

impl From<Trace> for Tile {
    fn from(value: Trace) -> Self {
        Self::Trace(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    row: usize,
    col: usize,
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.row, self.col)
    }
}

impl Position {
    fn is_neighbor(&self, other: Self) -> bool {
        if self.row == other.row {
            if self.col > other.col {
                self.col - other.col == 1
            } else {
                other.col - self.col == 1
            }
        } else if self.col == other.col {
            if self.row > other.row {
                self.row - other.row == 1
            } else {
                other.row - self.row == 1
            }
        } else {
            false
        }
    }

    fn get_neighbor(&self, dir: Direction) -> Position {
        match dir {
            Direction::Left => Self {
                row: self.row,
                col: self.col - 1,
            },
            Direction::Up => Self {
                row: self.row - 1,
                col: self.col,
            },
            Direction::Right => Self {
                row: self.row,
                col: self.col + 1,
            },
            Direction::Down => Self {
                row: self.row + 1,
                col: self.col,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match self {
            Self::Left => "←",
            Self::Up => "↑",
            Self::Right => "→",
            Self::Down => "↓",
        };
        write!(f, "{out}")
    }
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

    fn neighbor_pos(&self, pos: Position, dir: Direction) -> Option<Position> {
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
        Some(neighbor_pos)
    }

    fn neighbor(&self, pos: Position, dir: Direction) -> Neighbor {
        let neighbor_pos = match self.neighbor_pos(pos, dir) {
            Some(pos) => pos,
            None => return Neighbor::Edge,
        };
        match self.get(neighbor_pos) {
            Some(neighbor_tile) => Neighbor::from(*neighbor_tile),
            None => Neighbor::Edge,
        }
    }

    fn trace_path(&self, initial_pos: Position, initial_dir: Direction) -> Result<Path, String> {
        let mut current_pos = initial_pos;
        let mut current_dir = initial_dir;
        let mut path = Path::new(current_pos, current_dir);

        loop {
            let neighbor_pos = self.neighbor_pos(current_pos, current_dir).ok_or(format!(
                "failed to get position {current_dir} of {current_pos}"
            ))?;
            let neighbor_tile = self.get(neighbor_pos).ok_or(format!(
                "failed to get {current_dir} neighbor of {current_pos}"
            ))?;
            let neighbor_trace = match neighbor_tile.as_trace() {
                Some(trace) => trace,
                None => break,
            };
            let neighbor_dir = Connections::from(neighbor_trace)
                .as_directions()
                .into_iter()
                .find(|&dir| dir != current_dir.opposite())
                .ok_or(format!("failed to get direction of {current_pos}"))?;
            path.push(neighbor_dir);
            current_pos = neighbor_pos;
            current_dir = neighbor_dir;
        }

        Ok(path)
    }
}

#[derive(Debug)]
enum PathError {
    Duplicate(Position),
    SeedMismatch(Position, Position),
}

impl From<PathError> for String {
    fn from(value: PathError) -> Self {
        match value {
            PathError::Duplicate(pos) => format!("path already contains position {pos}"),
            PathError::SeedMismatch(seed1, seed2) => {
                format!("path halves have different seeds ({seed1} vs. {seed2})")
            }
        }
    }
}

#[derive(Debug, PartialEq)]
struct Path {
    dirs: VecDeque<Direction>,
    start_pos: Position,
}

impl Path {
    fn new(start_pos: Position, start_dir: Direction) -> Self {
        Self {
            dirs: VecDeque::from([start_dir]),
            start_pos,
        }
    }

    fn iter(&self) -> impl Iterator<Item = Position> {
        let moves = self.dirs.range(..self.dirs.len() - 1);
        iter::once(self.start_pos).chain(moves.scan(self.start_pos, |pos, &dir| {
            *pos = pos.get_neighbor(dir);
            Some(*pos)
        }))
    }

    fn push(&mut self, dir: Direction) {
        self.dirs.push_back(dir);
    }

    fn front(&self) -> Position {
        self.iter().last().unwrap()
    }

    fn back(&self) -> Position {
        self.start_pos
    }

    fn reverse(self) -> Path {
        todo!()
    }

    fn from_halves(backward: Path, forward: Path) -> Result<Self, PathError> {
        println!("bw: {backward}");
        println!("fw: {forward}");
        let backward_seed = backward.back();
        let forward_seed = forward.back();
        if backward_seed != forward_seed {
            return Err(PathError::SeedMismatch(backward_seed, forward_seed));
        }
        let start_pos = backward.front();
        println!("start: {start_pos}");
        let dirs = backward
            .dirs
            .into_iter()
            .rev()
            .map(|dir| dir.opposite())
            .chain(forward.dirs.into_iter())
            .collect();
        println!("dirs: {dirs:?}");
        Ok(Self { dirs, start_pos })
    }
}

impl Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .iter()
            .map(|pos| pos.to_string())
            .collect::<Vec<_>>()
            .join(" -> ");
        write!(f, "{out}")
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

    fn second(&self, input: &str) -> Result<String, String> {
        let mainboard = Mainboard::try_from(input)?;
        println!("{mainboard}");
        let (initial_pos, start_trace) = mainboard
            .iter_pos()
            .flat_map(|pos| {
                mainboard
                    .get(pos)
                    .and_then(|tile| tile.as_trace())
                    .map(|trace| (pos, trace))
            })
            .next()
            .ok_or("failed to find trace start")?;
        let start_dirs = Connections::from(start_trace).as_directions();
        let (forward_dir, backward_dir) = match start_dirs.as_slice() {
            [forward_dir, backward_dir] => (*forward_dir, *backward_dir),
            _ => {
                return Err(format!(
                    "expected two path tracing directions, got {}",
                    start_dirs.len()
                ));
            }
        };

        let path = Path::from_halves(
            mainboard.trace_path(initial_pos, backward_dir)?,
            mainboard.trace_path(initial_pos, forward_dir)?,
        )?;
        println!("{path}");
        Ok("hello".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_answer_is_correct() {
        let input = std::fs::read_to_string("inputs/day09/input.txt").unwrap();
        let answer = std::fs::read_to_string("inputs/day09/part1.txt").unwrap();
        let puzzle = Puzzle {};
        assert_eq!(puzzle.first(input.trim()), Ok(answer.trim().to_string()))
    }

    #[test]
    fn path_is_correctly_traced() {
        let input = "F--7\n\
                     ...|\n\
                     ..-J";
        let mainboard = Mainboard::try_from(input).unwrap();
        let start_pos = Position { row: 0, col: 0 };
        let path = mainboard.trace_path(start_pos, Direction::Right).unwrap();
        let positions = path.iter().collect::<Vec<Position>>();
        assert_eq!(
            positions,
            vec![
                Position { row: 0, col: 0 },
                Position { row: 0, col: 1 },
                Position { row: 0, col: 2 },
                Position { row: 0, col: 3 },
                Position { row: 1, col: 3 },
                Position { row: 2, col: 3 },
                Position { row: 2, col: 2 },
            ]
        )
    }

    #[test]
    fn path_is_correctly_reversed() {
        let input = "F--7\n\
                     ...|\n\
                     ..-J";
        let mainboard = Mainboard::try_from(input).unwrap();
        let start_pos = Position { row: 0, col: 0 };
        let path = mainboard.trace_path(start_pos, Direction::Right).unwrap();
        let reversed = path.reverse();
        let positions = reversed.iter().collect::<Vec<Position>>();
        assert_eq!(
            positions,
            vec![
                Position { row: 2, col: 2 },
                Position { row: 2, col: 3 },
                Position { row: 1, col: 3 },
                Position { row: 0, col: 3 },
                Position { row: 0, col: 2 },
                Position { row: 0, col: 1 },
                Position { row: 0, col: 0 },
            ]
        )
    }
}
