use std::{collections::HashSet, fmt::Display};

use crate::Solvable;

const GROUND: char = '.';
const TREE: char = '#';

#[derive(PartialEq)]
enum Tile {
    Ground,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            GROUND => Ok(Self::Ground),
            TREE => Ok(Self::Tree),
            _ => Err(format!("unknown tile: {value}")),
        }
    }
}

impl Tile {
    fn as_char(&self) -> char {
        match self {
            Self::Ground => GROUND,
            Self::Tree => TREE,
        }
    }
}

struct Map {
    rows: Vec<Vec<Tile>>,
}

impl TryFrom<&str> for Map {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut rows = Vec::new();
        for row in value.split('\n') {
            rows.push(
                row.chars()
                    .map(Tile::try_from)
                    .collect::<Result<Vec<_>, String>>()?,
            );
        }
        Ok(Self { rows })
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .rows
            .iter()
            .map(|row| row.iter().map(|t| t.as_char()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{out}")
    }
}

impl Map {
    fn row_count(&self) -> usize {
        self.rows.len()
    }

    fn col_count(&self) -> usize {
        self.rows[0].len()
    }

    fn iter_pos(&self) -> impl Iterator<Item = Pos> {
        (0..self.row_count()).into_iter().flat_map(|i_row| {
            (0..self.col_count()).into_iter().map(move |i_col| Pos {
                row: i_row,
                col: i_col,
            })
        })
    }

    fn iter_trees(&self) -> impl Iterator<Item = Pos> {
        self.iter_pos().filter(|pos| self.has_tree(pos))
    }

    fn has_tree(&self, pos: &Pos) -> bool {
        self.rows
            .get(pos.row)
            .and_then(|col| col.get(pos.col))
            .filter(|&tile| *tile == Tile::Tree)
            .is_some()
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Pos {
    row: usize,
    col: usize,
}

impl Pos {
    fn try_from_signed(row: isize, col: isize) -> Option<Self> {
        if row < 0 && col < 0 {
            return None;
        }
        Some(Self {
            row: row as usize,
            col: col as usize,
        })
    }
}

fn is_valid_tree(map: &Map, visited: &HashSet<Pos>, pos: &Pos) -> bool {
    map.has_tree(pos) && !visited.contains(pos)
}

fn find_squares(map: &Map) -> usize {
    let mut visited = HashSet::new();
    map.iter_trees()
        .map(|first_corner| {
            visited.insert(first_corner);
            map.iter_trees()
                .filter(|candidate| !visited.contains(candidate))
                .filter(|second_corner| {
                    let row_dist = second_corner.row as isize - first_corner.row as isize;
                    let col_dist = second_corner.col as isize - first_corner.col as isize;
                    Pos::try_from_signed(
                        second_corner.row as isize + col_dist,
                        second_corner.col as isize - row_dist,
                    )
                    .filter(|pos| is_valid_tree(map, &visited, pos))
                    .and_then(|third_corner| {
                        Pos::try_from_signed(
                            third_corner.row as isize - row_dist,
                            third_corner.col as isize - col_dist,
                        )
                    })
                    .filter(|pos| is_valid_tree(map, &visited, pos))
                    .is_some()
                })
                .count()
        })
        .sum()
}

fn find_aligned_squares(map: &Map) -> usize {
    map.iter_trees()
        .map(|top_left| {
            map.rows[top_left.row]
                .iter()
                .enumerate()
                .filter(|(i_col, _)| *i_col > top_left.col)
                .map(|(i_col, _)| Pos {
                    row: top_left.row,
                    col: i_col,
                })
                .filter(|pos| map.has_tree(pos))
                .filter(|top_right| {
                    let length = top_right.col - top_left.col;
                    let bottom_right = Pos {
                        row: top_right.row + length,
                        col: top_right.col,
                    };
                    let bottom_left = Pos {
                        row: bottom_right.row,
                        col: bottom_right.col - length,
                    };
                    map.has_tree(&bottom_right) && map.has_tree(&bottom_left)
                })
                .count()
        })
        .sum()
}

#[derive(Debug)]
pub struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let map = Map::try_from(input)?;
        Ok(find_aligned_squares(&map).to_string())
    }

    fn second(&self, input: &str) -> Result<String, String> {
        let map = Map::try_from(input)?;
        Ok(find_squares(&map).to_string())
    }
}
