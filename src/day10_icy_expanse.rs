use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

use crate::Solvable;

const PATH: char = '.';
const CRYSTAL: char = '#';
const ROBOT: char = '@';
const SHELTER: char = 'S';

#[derive(Debug, Clone, Copy)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    fn is_robot(&self) -> bool {
        matches!(self, Self::Robot)
    }

    fn is_shelter(&self) -> bool {
        matches!(self, Self::Shelter)
    }

    fn can_move_from(&self) -> bool {
        matches!(self, Self::Path | Self::Robot)
    }

    fn can_move_to(&self) -> bool {
        matches!(self, Self::Path | Self::Shelter)
    }
}

impl TryFrom<char> for Tile {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        let tile = match value {
            PATH => Self::Path,
            CRYSTAL => Self::Crystal,
            ROBOT => Self::Robot,
            SHELTER => Self::Shelter,
            _ => return Err(format!("unknown tile {value}")),
        };
        Ok(tile)
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            Self::Path => PATH,
            Self::Crystal => CRYSTAL,
            Self::Robot => ROBOT,
            Self::Shelter => SHELTER,
        };
        write!(f, "{char}")
    }
}

struct Region {
    tiles: Vec<Vec<Tile>>,
    robots: Vec<Pos>,
    n_rows: usize,
    n_cols: usize,
}

impl TryFrom<&str> for Region {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        fn enumerate(tiles: &[Vec<Tile>]) -> impl Iterator<Item = (Pos, Tile)> {
            tiles.iter().enumerate().flat_map(|(i_row, row)| {
                row.iter().enumerate().map(move |(i_col, tile)| {
                    (
                        Pos {
                            row: i_row,
                            col: i_col,
                        },
                        *tile,
                    )
                })
            })
        }

        let tiles = value
            .split("\n")
            .map(|raw| {
                raw.chars()
                    .map(Tile::try_from)
                    .collect::<Result<Vec<_>, Self::Error>>()
            })
            .collect::<Result<Vec<_>, Self::Error>>()?;
        let robots: Vec<Pos> = enumerate(&tiles)
            .filter_map(|(pos, tile)| tile.is_robot().then_some(pos))
            .collect();
        let n_rows = tiles.len();
        let n_cols = tiles.first().ok_or("tiles is empty")?.len();
        Ok(Self {
            tiles,
            robots,
            n_rows,
            n_cols,
        })
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self
            .tiles
            .iter()
            .map(|row| row.iter().map(|tile| tile.to_string()).collect::<String>())
            .chain(std::iter::once("Robots:".to_string()))
            .chain(self.robots.iter().map(|robot| robot.to_string()))
            .collect::<Vec<_>>();
        write!(f, "{}", out.join("\n"))
    }
}

impl Region {
    fn get_tile(&self, pos: Pos) -> Option<Tile> {
        self.tiles
            .get(pos.row)
            .and_then(|row| row.get(pos.col))
            .copied()
    }

    fn possible_robot_moves(&self, pos: Pos) -> HashSet<Pos> {
        let tile = match self.get_tile(pos) {
            Some(tile) => tile,
            None => return HashSet::new(),
        };
        if !tile.can_move_from() {
            return HashSet::new();
        }
        let mut moves = HashSet::new();
        if pos.col > 0 {
            let left_neighbor = Pos {
                row: pos.row,
                col: pos.col - 1,
            };
            if let Some(tile) = self.get_tile(left_neighbor)
                && tile.can_move_to()
            {
                moves.insert(left_neighbor);
            }
        }
        if pos.row > 0 {
            let up_neighbor = Pos {
                row: pos.row - 1,
                col: pos.col,
            };
            if let Some(tile) = self.get_tile(up_neighbor)
                && tile.can_move_to()
            {
                moves.insert(up_neighbor);
            }
        }
        let right_col = pos.col + 1;
        if right_col < self.n_cols {
            let right_neighbor = Pos {
                row: pos.row,
                col: right_col,
            };
            if let Some(tile) = self.get_tile(right_neighbor)
                && tile.can_move_to()
            {
                moves.insert(right_neighbor);
            }
        }
        let down_row = pos.row + 1;
        if down_row < self.n_rows {
            let down_neighbor = Pos {
                row: down_row,
                col: pos.col,
            };
            if let Some(tile) = self.get_tile(down_neighbor)
                && tile.can_move_to()
            {
                moves.insert(down_neighbor);
            }
        }
        moves
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Pos {
    row: usize,
    col: usize,
}

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.row, self.col)
    }
}

fn shortest_path_to_shelter(region: &Region, origin: Pos) -> Result<Vec<Pos>, String> {
    let mut visited = HashSet::from([origin]);
    let mut queue = VecDeque::from([origin]);
    let mut parents = HashMap::from([(origin, None)]);
    let mut shelter = None;
    while let Some(current) = queue.pop_front() {
        for new in region.possible_robot_moves(current) {
            if !visited.contains(&new) {
                visited.insert(new);
                parents.insert(new, Some(current));
                queue.push_back(new);
            }
            if region
                .get_tile(new)
                .ok_or(format!("failed to get tile at pos {new}"))?
                .is_shelter()
            {
                shelter = Some(new);
                break;
            }
        }
    }
    let mut current = shelter.ok_or("failed to find shelter")?;
    let mut path = Vec::from([current]);
    while let Some(parent) = parents
        .get(&current)
        .ok_or(format!("failed to get parent of {current}"))?
    {
        current = *parent;
        path.push(current);
    }
    path.reverse();
    Ok(path)
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let regions = input
            .split("\n\n")
            .map(Region::try_from)
            .collect::<Result<Vec<Region>, String>>()?;
        let n_instructions_per_region = regions
            .iter()
            .map(|region| {
                let n_instructions_per_robot = region
                    .robots
                    .iter()
                    .map(|robot| {
                        shortest_path_to_shelter(region, *robot).map(|path| path.len() - 1)
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                Ok(n_instructions_per_robot.iter().sum())
            })
            .collect::<Result<Vec<usize>, String>>()?;
        Ok(n_instructions_per_region
            .iter()
            .product::<usize>()
            .to_string())
    }

    fn second(&self, _input: &str) -> Result<String, String> {
        todo!()
    }
}
