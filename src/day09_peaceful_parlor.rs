use std::{collections::HashSet, fmt::Display, iter};

use crate::{Solvable, day09_peaceful_parlor::Edge::Connected};

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const VERTICAL: char = '|';
const HORIZONTAL: char = '-';
const BELOW_RIGHT: char = 'F';
const BELOW_LEFT: char = '7';
const ABOVE_RIGHT: char = 'L';
const ABOVE_LEFT: char = 'J';

#[derive(Debug, Clone, Copy, PartialEq)]
enum Edge {
    Unkown,
    Connected,
    Blocked,
}

impl Display for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match self {
            Self::Unkown => "U",
            Self::Connected => "C",
            Self::Blocked => "B",
        };
        write!(f, "{out}")
    }
}

#[derive(Debug)]
struct Tile {
    left: Edge,
    above: Edge,
    right: Edge,
    below: Edge,
}

impl TryFrom<char> for Tile {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let cell = match value {
            OBSTRUCTION => Self {
                left: Edge::Blocked,
                above: Edge::Blocked,
                right: Edge::Blocked,
                below: Edge::Blocked,
            },
            DAMAGED => Self {
                left: Edge::Unkown,
                above: Edge::Unkown,
                right: Edge::Unkown,
                below: Edge::Unkown,
            },
            VERTICAL => Self {
                left: Edge::Blocked,
                above: Edge::Connected,
                right: Edge::Blocked,
                below: Edge::Connected,
            },
            HORIZONTAL => Self {
                left: Edge::Connected,
                above: Edge::Blocked,
                right: Edge::Connected,
                below: Edge::Blocked,
            },
            BELOW_RIGHT => Self {
                left: Edge::Blocked,
                above: Edge::Blocked,
                right: Edge::Connected,
                below: Edge::Connected,
            },
            BELOW_LEFT => Self {
                left: Edge::Connected,
                above: Edge::Blocked,
                right: Edge::Blocked,
                below: Edge::Connected,
            },
            ABOVE_RIGHT => Self {
                left: Edge::Blocked,
                above: Edge::Connected,
                right: Edge::Connected,
                below: Edge::Blocked,
            },
            ABOVE_LEFT => Self {
                left: Edge::Connected,
                above: Edge::Connected,
                right: Edge::Blocked,
                below: Edge::Blocked,
            },
            _ => return Err(format!("failed to parse cell from {value}")),
        };
        Ok(cell)
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

impl Tile {
    fn to_char(&self) -> char {
        match [&self.left, &self.above, &self.right, &self.below] {
            [Edge::Blocked, Edge::Blocked, Edge::Blocked, Edge::Blocked] => OBSTRUCTION,
            [
                Edge::Blocked,
                Edge::Connected,
                Edge::Blocked,
                Edge::Connected,
            ] => VERTICAL,
            [
                Edge::Connected,
                Edge::Blocked,
                Edge::Connected,
                Edge::Blocked,
            ] => HORIZONTAL,
            [
                Edge::Blocked,
                Edge::Blocked,
                Edge::Connected,
                Edge::Connected,
            ] => BELOW_RIGHT,
            [
                Edge::Connected,
                Edge::Blocked,
                Edge::Blocked,
                Edge::Connected,
            ] => BELOW_LEFT,
            [
                Edge::Blocked,
                Edge::Connected,
                Edge::Connected,
                Edge::Blocked,
            ] => ABOVE_RIGHT,
            [
                Edge::Connected,
                Edge::Connected,
                Edge::Blocked,
                Edge::Blocked,
            ] => ABOVE_LEFT,
            _ => DAMAGED,
        }
    }

    fn print_time(&self) -> usize {
        match self.to_char() {
            VERTICAL => 2,
            HORIZONTAL => 3,
            BELOW_RIGHT => 5,
            BELOW_LEFT => 7,
            ABOVE_RIGHT => 11,
            ABOVE_LEFT => 13,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    orientation: Orientation,
    i_row: usize,
    i_col: usize,
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.orientation, self.i_row, self.i_col)
    }
}

impl Position {
    fn get_neighbors(&self) -> [Position; 6] {
        let [a, b, c] = self.before_flank();
        let [d, e, f] = self.after_flank();
        [a, b, c, d, e, f]
    }

    fn before_flank(&self) -> [Position; 3] {
        match self.orientation {
            Orientation::Horizontal => [
                Position {
                    orientation: Orientation::Horizontal,
                    i_row: self.i_row - 1,
                    i_col: self.i_col,
                },
                Position {
                    orientation: Orientation::Vertical,
                    i_row: self.i_row - 1,
                    i_col: self.i_col,
                },
                Position {
                    orientation: Orientation::Vertical,
                    i_row: self.i_row - 1,
                    i_col: self.i_col + 1,
                },
            ],
            Orientation::Vertical => [
                Position {
                    orientation: Orientation::Vertical,
                    i_row: self.i_row,
                    i_col: self.i_col - 1,
                },
                Position {
                    orientation: Orientation::Horizontal,
                    i_row: self.i_row,
                    i_col: self.i_col - 1,
                },
                Position {
                    orientation: Orientation::Horizontal,
                    i_row: self.i_row + 1,
                    i_col: self.i_col - 1,
                },
            ],
        }
    }

    fn after_flank(&self) -> [Position; 3] {
        match self.orientation {
            Orientation::Horizontal => [
                Position {
                    orientation: Orientation::Horizontal,
                    i_row: self.i_row + 1,
                    i_col: self.i_col,
                },
                Position {
                    orientation: Orientation::Vertical,
                    i_row: self.i_row,
                    i_col: self.i_col,
                },
                Position {
                    orientation: Orientation::Vertical,
                    i_row: self.i_row,
                    i_col: self.i_col + 1,
                },
            ],
            Orientation::Vertical => [
                Position {
                    orientation: Orientation::Vertical,
                    i_row: self.i_row,
                    i_col: self.i_col + 1,
                },
                Position {
                    orientation: Orientation::Horizontal,
                    i_row: self.i_row,
                    i_col: self.i_col,
                },
                Position {
                    orientation: Orientation::Horizontal,
                    i_row: self.i_row + 1,
                    i_col: self.i_col,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Mainboard {
    horizontal: Vec<Vec<Edge>>,
    vertical: Vec<Vec<Edge>>,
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
                    .collect::<Result<Vec<_>, String>>()
            })
            .collect::<Result<Vec<_>, String>>()?;
        let n_rows = tiles.len();
        let n_cols = tiles
            .iter()
            .map(|row| row.len())
            .next()
            .ok_or(format!("failed to parse mainboard from {value}: empty"))?;
        let mut horizontal = iter::once(iter::repeat_n(Edge::Blocked, n_cols).collect::<Vec<_>>())
            .chain(iter::repeat_n(
                iter::repeat_n(Edge::Unkown, n_cols).collect::<Vec<_>>(),
                n_rows - 1,
            ))
            .chain(iter::once(
                iter::repeat_n(Edge::Blocked, n_cols).collect::<Vec<_>>(),
            ))
            .collect::<Vec<_>>();
        let mut vertical = iter::repeat_n(
            iter::once(Edge::Blocked)
                .chain(iter::repeat_n(Edge::Unkown, n_cols - 1))
                .chain(iter::once(Edge::Blocked))
                .collect::<Vec<_>>(),
            n_rows,
        )
        .collect::<Vec<_>>();
        for (i_row, row) in tiles.into_iter().enumerate() {
            for (i_col, tile) in row.into_iter().enumerate() {
                let above = &mut horizontal[i_row][i_col];
                if matches!(above, Edge::Unkown) {
                    *above = tile.above;
                }
                let below = &mut horizontal[i_row + 1][i_col];
                if matches!(below, Edge::Unkown) {
                    *below = tile.below;
                }
                let left = &mut vertical[i_row][i_col];
                if matches!(left, Edge::Unkown) {
                    *left = tile.left;
                }
                let right = &mut vertical[i_row][i_col + 1];
                if matches!(right, Edge::Unkown) {
                    *right = tile.right;
                }
            }
        }
        Ok(Self {
            horizontal,
            vertical,
            n_rows,
            n_cols,
        })
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = (0..self.n_rows)
            .map(|i_row| {
                (0..self.n_cols)
                    .map(move |i_col| self.get_tile(i_row, i_col).to_string())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{out}")
    }
}

impl Mainboard {
    fn get_tile(&self, i_row: usize, i_col: usize) -> Tile {
        let above = self.horizontal[i_row][i_col];
        let below = self.horizontal[i_row + 1][i_col];
        let left = self.vertical[i_row][i_col];
        let right = self.vertical[i_row][i_col + 1];
        Tile {
            above,
            below,
            left,
            right,
        }
    }

    fn possible_edges(&self, position: &Position) -> Vec<Edge> {
        fn count_edges(
            mainboard: &Mainboard,
            edges: &[Position],
            filter: impl Fn(Edge) -> bool,
        ) -> usize {
            edges
                .iter()
                .filter(|position| {
                    let edge = mainboard.get_edge(position);
                    filter(edge)
                })
                .count()
        }

        let edge = self.get_edge(position);
        if !matches!(edge, Edge::Unkown) {
            return vec![edge];
        }
        let is_blocked = |edge| matches!(edge, Edge::Blocked);
        let is_connected = |edge| matches!(edge, Edge::Connected);

        let before_flank = position.before_flank();
        let after_flank = position.after_flank();
        let before_flank_connected = count_edges(self, &before_flank, is_connected);
        let before_flank_blocked = count_edges(self, &before_flank, is_blocked);
        let after_flank_connected = count_edges(self, &after_flank, is_connected);
        let after_flank_blocked = count_edges(self, &after_flank, is_blocked);

        [Edge::Blocked, Connected]
            .into_iter()
            .filter(|edge| match edge {
                Edge::Blocked => before_flank_blocked < 2 && after_flank_blocked < 2,
                Edge::Connected => before_flank_connected < 2 && after_flank_connected < 2,
                _ => panic!(),
            })
            .collect::<Vec<Edge>>()
    }

    fn print_time(&self) -> usize {
        self.iter_tiles()
            .map(|(i_row, i_col)| {
                let tile = self.get_tile(i_row, i_col);
                let position_factor = 1 + i_row + i_col * 1000;
                tile.print_time() * position_factor
            })
            .sum()
    }

    fn iter_tiles(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let (n_rows, n_cols) = (self.n_rows, self.n_cols);
        (0..n_rows).flat_map(move |i_row| (0..n_cols).map(move |i_col| (i_row, i_col)))
    }

    fn iter_edges(&self) -> impl Iterator<Item = Position> + use<> {
        let (n_rows, n_cols) = (self.n_rows, self.n_cols);
        (0..n_rows).flat_map(move |i_row| {
            (0..n_cols).flat_map(move |i_col| {
                let mut edges = vec![
                    Position {
                        orientation: Orientation::Vertical,
                        i_row,
                        i_col,
                    },
                    Position {
                        orientation: Orientation::Horizontal,
                        i_row,
                        i_col,
                    },
                ];
                if i_col + 1 == n_cols {
                    edges.push(Position {
                        orientation: Orientation::Vertical,
                        i_row,
                        i_col: i_col + 1,
                    });
                }
                if i_row + 1 == n_rows {
                    edges.push(Position {
                        orientation: Orientation::Horizontal,
                        i_row: i_row + 1,
                        i_col,
                    });
                }
                edges.into_iter()
            })
        })
    }

    fn iter_unknown(&self) -> impl Iterator<Item = Position> {
        self.iter_edges().filter(|position| {
            let edge = self.get_edge(position);
            matches!(edge, Edge::Unkown)
        })
    }

    fn get_edge(&self, position: &Position) -> Edge {
        let edges = match position.orientation {
            Orientation::Horizontal => &self.horizontal,
            Orientation::Vertical => &self.vertical,
        };
        edges[position.i_row][position.i_col]
    }

    fn set_edge(&mut self, position: &Position, new: Edge) -> Edge {
        let edges = match position.orientation {
            Orientation::Horizontal => &mut self.horizontal,
            Orientation::Vertical => &mut self.vertical,
        };
        let previous = edges[position.i_row][position.i_col];
        edges[position.i_row][position.i_col] = new;
        previous
    }

    fn get_path(&self, position: &Position) -> Vec<Position> {
        if !matches!(self.get_edge(position), Edge::Connected) {
            panic!("path starting edge must be connected")
        }
        let mut current = *position;
        let mut visited = HashSet::from([current]);
        let mut order = Vec::from([current]);

        loop {
            let neigbors = current.get_neighbors();
            let next = neigbors.into_iter().find(|position| {
                if visited.contains(position) {
                    return false;
                }
                let edge = self.get_edge(position);
                matches!(edge, Edge::Connected)
            });
            match next {
                Some(next) => {
                    visited.insert(next);
                    order.push(next);
                    current = next;
                }
                None => break,
            }
        }
        order
    }

    fn iter_obstructions(&self) -> impl Iterator<Item = (usize, usize)> {
        self.iter_tiles()
            .filter(|(i_row, i_col)| self.get_tile(*i_row, *i_col).to_char() == OBSTRUCTION)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Orientation {
    Horizontal,
    Vertical,
}

impl Display for Orientation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match self {
            Self::Horizontal => '-',
            Self::Vertical => '|',
        };
        write!(f, "{out}")
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut mainboard = Mainboard::try_from(input)?;
        loop {
            let mut changed = false;
            let unknown = mainboard.iter_unknown().collect::<Vec<_>>();
            for position in unknown {
                if let [edge] = mainboard.possible_edges(&position).as_slice() {
                    mainboard.set_edge(&position, *edge);
                    changed = true
                }
            }
            if !changed {
                break;
            }
        }
        Ok(mainboard.print_time().to_string())
    }

    fn second(&self, input: &str) -> Result<String, String> {
        let mut mainboard = Mainboard::try_from(input)?;
        let target_path_length =
            (mainboard.n_rows * mainboard.n_cols) - mainboard.iter_obstructions().count();
        deduce(&mut mainboard);

        let position = mainboard.iter_unknown().next().unwrap();
        for edge in mainboard.possible_edges(&position) {
            if find(&mut mainboard, &position, edge, target_path_length).is_some() {
                deduce(&mut mainboard);
                return Ok(mainboard.print_time().to_string());
            }
        }
        Err("not found".to_string())
    }
}

fn find(
    mainboard: &mut Mainboard,
    position: &Position,
    edge: Edge,
    target_loop_length: usize,
) -> Option<Vec<Position>> {
    let (originals, closed_loop) = step(mainboard, position, edge);
    if let Some(closed_loop) = closed_loop {
        if closed_loop.len() == target_loop_length {
            return Some(closed_loop);
        }
        restore(mainboard, &originals);
        return None;
    }
    let position = mainboard.iter_unknown().next();
    let position = match position {
        Some(position) => position,
        None => {
            restore(mainboard, &originals);
            return None;
        }
    };
    for edge in mainboard.possible_edges(&position) {
        let found = find(mainboard, &position, edge, target_loop_length);
        if found.is_some() {
            return found;
        }
    }
    restore(mainboard, &originals);
    None
}

fn restore(mainboard: &mut Mainboard, originals: &[(Position, Edge)]) {
    for (position, original) in originals {
        mainboard.set_edge(position, *original);
    }
}

fn step(
    mainboard: &mut Mainboard,
    position: &Position,
    edge: Edge,
) -> (Vec<(Position, Edge)>, Option<Vec<Position>>) {
    let (original, closed_loop) = set_edge(mainboard, position, edge);
    if closed_loop.is_some() {
        return (vec![original], closed_loop);
    }
    let (mut originals, closed_loop) = deduce(mainboard);
    originals.push(original);
    (originals, closed_loop)
}

fn set_edge(
    mainboard: &mut Mainboard,
    position: &Position,
    edge: Edge,
) -> ((Position, Edge), Option<Vec<Position>>) {
    let mut closed_loop = None;
    let original = mainboard.set_edge(position, edge);
    if matches!(edge, Edge::Connected) {
        let path = mainboard.get_path(position);
        if is_loop(&path) {
            closed_loop = Some(path);
        }
    }
    ((*position, original), closed_loop)
}

fn deduce(mainboard: &mut Mainboard) -> (Vec<(Position, Edge)>, Option<Vec<Position>>) {
    let mut originals = Vec::new();
    loop {
        let mut changed = false;
        let unknown = mainboard.iter_unknown().collect::<Vec<_>>();
        for position in unknown {
            if let [edge] = mainboard.possible_edges(&position).as_slice() {
                let (original, closed_loop) = set_edge(mainboard, &position, *edge);
                originals.push(original);
                if closed_loop.is_some() {
                    return (originals, closed_loop);
                }
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (originals, None)
}

fn is_loop(path: &[Position]) -> bool {
    if path.len() < 4 {
        return false;
    }
    let head = path[0];
    let tail = path[path.len() - 1];
    tail.get_neighbors()
        .iter()
        .find(|edge| **edge == head)
        .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! pos {
        (V, $i_row:expr, $i_col:expr) => {
            Position {
                orientation: Orientation::Vertical,
                i_row: $i_row,
                i_col: $i_col,
            }
        };
        (H, $i_row:expr, $i_col:expr) => {
            Position {
                orientation: Orientation::Horizontal,
                i_row: $i_row,
                i_col: $i_col,
            }
        };
    }

    #[test]
    fn edge_iteration_is_correct() {
        let input = "F-7\n\
                     L-J";
        let mainboard = Mainboard::try_from(input).unwrap();
        let edges = mainboard.iter_edges().collect::<Vec<_>>();
        assert_eq!(
            edges,
            vec![
                pos!(V, 0, 0),
                pos!(H, 0, 0),
                pos!(V, 0, 1),
                pos!(H, 0, 1),
                pos!(V, 0, 2),
                pos!(H, 0, 2),
                pos!(V, 0, 3),
                pos!(V, 1, 0),
                pos!(H, 1, 0),
                pos!(H, 2, 0),
                pos!(V, 1, 1),
                pos!(H, 1, 1),
                pos!(H, 2, 1),
                pos!(V, 1, 2),
                pos!(H, 1, 2),
                pos!(V, 1, 3),
                pos!(H, 2, 2),
            ]
        )
    }

    #[test]
    fn possible_edges_is_correct() {
        let input = "#|#\n\
                     -.7\n\
                     #.#";
        let mainboard = Mainboard::try_from(input).unwrap();
        let edges = mainboard.possible_edges(&pos!(H, 2, 1));
        assert_eq!(edges, vec![])
    }

    #[test]
    fn possible_edges_is_correct1() {
        let input = "#|#\n\
                     -.#\n\
                     #.#\n\
                     #|#";
        let mainboard = Mainboard::try_from(input).unwrap();
        let edges = mainboard.possible_edges(&pos!(H, 2, 1));
        assert_eq!(edges, vec![])
    }
}
