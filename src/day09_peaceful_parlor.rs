use std::{collections::HashSet, fmt::Display, iter, path};

use crate::Solvable;

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const VERTICAL: char = '|';
const HORIZONTAL: char = '-';
const BELOW_RIGHT: char = 'F';
const BELOW_LEFT: char = '7';
const ABOVE_RIGHT: char = 'L';
const ABOVE_LEFT: char = 'J';

#[derive(Debug, Clone, Copy)]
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

#[derive(Debug, Clone)]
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

    fn deduce(&mut self, i_row: usize, i_col: usize) -> Option<bool> {
        let horizontal = &mut self.horizontal;
        let vertical = &mut self.vertical;
        let edges = [
            (Orientation::Horizontal, i_row, i_col),
            (Orientation::Horizontal, i_row + 1, i_col),
            (Orientation::Vertical, i_row, i_col),
            (Orientation::Vertical, i_row, i_col + 1),
        ];
        let unknown = edges
            .iter()
            .enumerate()
            .filter(|(_, (edges, i_row, i_col))| match *edges {
                Orientation::Horizontal => matches!(horizontal[*i_row][*i_col], Edge::Unkown),
                Orientation::Vertical => matches!(vertical[*i_row][*i_col], Edge::Unkown),
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if unknown.is_empty() {
            return Some(false);
        }
        let blocked = edges
            .iter()
            .enumerate()
            .filter(|(_, (edges, i_row, i_col))| match *edges {
                Orientation::Horizontal => matches!(horizontal[*i_row][*i_col], Edge::Blocked),
                Orientation::Vertical => matches!(vertical[*i_row][*i_col], Edge::Blocked),
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let mut deduced = None;
        if blocked.len() == 2 {
            deduced = Some(Edge::Connected);
        } else if blocked.len() > 2 {
            return None;
        } else {
            let connected = edges
                .iter()
                .enumerate()
                .filter(|(_, (edges, i_row, i_col))| match *edges {
                    Orientation::Horizontal => {
                        matches!(horizontal[*i_row][*i_col], Edge::Connected)
                    }
                    Orientation::Vertical => matches!(vertical[*i_row][*i_col], Edge::Connected),
                })
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            if connected.len() == 2 {
                deduced = Some(Edge::Blocked);
            } else if connected.len() > 2 {
                return None;
            }
        }
        if let Some(edge) = deduced {
            for index in unknown.iter() {
                let (edge_type, i_row, i_col) = edges[*index];
                match edge_type {
                    Orientation::Horizontal => horizontal[i_row][i_col] = edge,
                    Orientation::Vertical => vertical[i_row][i_col] = edge,
                }
            }
            Some(true)
        } else {
            Some(false)
        }
    }

    fn deduce_all(&mut self) -> bool {
        let n_rows = self.n_rows;
        let n_cols = self.n_cols;

        loop {
            let mut changed = false;
            for (i_row, i_col) in self.iter_tiles() {
                match self.deduce(i_row, i_col) {
                    Some(value) => changed = value,
                    None => return false,
                }
            }
            if !changed {
                break;
            }
        }
        true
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

    fn iter_edges(&self) -> impl Iterator<Item = (Orientation, usize, usize)> + use<> {
        let (n_rows, n_cols) = (self.n_rows, self.n_cols);
        (0..n_rows).flat_map(move |i_row| {
            (0..n_cols).flat_map(move |i_col| {
                [
                    (Orientation::Horizontal, i_row, i_col),
                    (Orientation::Horizontal, i_row + 1, i_col),
                    (Orientation::Vertical, i_row, i_col),
                    (Orientation::Vertical, i_row, i_col + 1),
                ]
                .into_iter()
            })
        })
    }

    fn iter_unknown(&self) -> impl Iterator<Item = (Orientation, usize, usize)> {
        self.iter_edges().filter(|(orientation, i_row, i_col)| {
            let edge = self.get_edge(*orientation, *i_row, *i_col);
            matches!(edge, Edge::Unkown)
        })
    }

    fn get_edge(&self, orientation: Orientation, i_row: usize, i_col: usize) -> Edge {
        let edges = match orientation {
            Orientation::Horizontal => &self.horizontal,
            Orientation::Vertical => &self.vertical,
        };
        edges[i_row][i_col]
    }

    fn set_edge(&mut self, orientation: Orientation, i_row: usize, i_col: usize, edge: Edge) {
        let edges = match orientation {
            Orientation::Horizontal => &mut self.horizontal,
            Orientation::Vertical => &mut self.vertical,
        };
        edges[i_row][i_col] = edge;
    }

    fn get_path(&self) -> Vec<(Orientation, usize, usize)> {
        let previous = (Orientation::Horizontal, 1, 0);
        let mut current = (Orientation::Vertical, 0, 1);
        let mut visited = HashSet::from([previous, current]);
        let mut order = Vec::from([previous, current]);

        loop {
            let (orientation, i_row, i_col) = current;
            let neighbors = orientation.get_neighbors(i_row, i_col);
            let next = neighbors.iter().find(|position| {
                if visited.contains(position) {
                    return false;
                }
                let (orientation, i_row, i_col) = position;
                let edge = self.get_edge(*orientation, *i_row, *i_col);
                matches!(edge, Edge::Connected)
            });
            match next {
                Some(next) => {
                    visited.insert(*next);
                    order.push(*next);
                    current = *next;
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

    fn with_edge(&self, orientation: Orientation, i_row: usize, i_col: usize, edge: Edge) -> Self {
        let mut mainboard = self.clone();
        mainboard.set_edge(orientation, i_row, i_col, edge);
        mainboard
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Orientation {
    Horizontal,
    Vertical,
}

impl Orientation {
    fn get_neighbors(&self, i_row: usize, i_col: usize) -> [(Orientation, usize, usize); 6] {
        match self {
            Orientation::Horizontal => [
                (Orientation::Horizontal, i_row - 1, i_col),
                (Orientation::Horizontal, i_row + 1, i_col),
                (Orientation::Vertical, i_row - 1, i_col),
                (Orientation::Vertical, i_row, i_col),
                (Orientation::Vertical, i_row - 1, i_col + 1),
                (Orientation::Vertical, i_row, i_col + 1),
            ],
            Orientation::Vertical => [
                (Orientation::Vertical, i_row, i_col - 1),
                (Orientation::Vertical, i_row, i_col + 1),
                (Orientation::Horizontal, i_row, i_col - 1),
                (Orientation::Horizontal, i_row + 1, i_col - 1),
                (Orientation::Horizontal, i_row, i_col),
                (Orientation::Horizontal, i_row + 1, i_col),
            ],
        }
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut mainboard = Mainboard::try_from(input)?;
        mainboard.deduce_all();
        Ok(mainboard.print_time().to_string())
    }

    fn second(&self, input: &str) -> Result<String, String> {
        let mut initial_mainboard = Mainboard::try_from(input)?;
        let target_path_length = (initial_mainboard.n_rows * initial_mainboard.n_cols)
            - initial_mainboard.iter_obstructions().count();

        match find(initial_mainboard, target_path_length) {
            Some(final_mainboard) => Ok(final_mainboard.print_time().to_string()),
            None => Err("not found".to_string()),
        }
    }
}

fn find(mut mainboard: Mainboard, target: usize) -> Option<Mainboard> {
    let path = mainboard.get_path();
    let path_length = path.len();
    if is_loop(&path) {
        if path_length == target {
            return Some(mainboard);
        } else {
            return None;
        }
    }
    // println!("============================================================");
    println!("{}", target - path_length);
    println!("{mainboard}");

    let mut found = None;
    let unknowns = mainboard.iter_unknown().collect::<Vec<_>>();
    for unknown in unknowns {
        let (orientation, i_row, i_col) = unknown;
        let mut next = mainboard.with_edge(orientation, i_row, i_col, Edge::Connected);
        if !next.deduce_all() {
            continue;
        };
        found = find(next, target);
        if found.is_some() {
            break;
        }
    }
    found
}

fn is_loop(path: &[(Orientation, usize, usize)]) -> bool {
    if path.len() < 4 {
        return false;
    }
    let (first_orientation, first_i_row, first_i_col) = path[0];
    let first_neighbors = first_orientation
        .get_neighbors(first_i_row, first_i_col)
        .into_iter()
        .collect::<HashSet<_>>();
    first_neighbors.contains(&path[path.len() - 1])
}

fn print_edges(edges: &Vec<Vec<Edge>>) -> String {
    edges
        .iter()
        .map(|row| row.iter().map(|edge| edge.to_string()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
