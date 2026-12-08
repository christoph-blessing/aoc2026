use std::collections::{HashMap, HashSet, VecDeque};

use crate::Solvable;

fn shortest_path(
    lights: &HashMap<usize, HashSet<usize>>,
    origin: usize,
    target: usize,
) -> Result<Vec<usize>, String> {
    let mut visited = HashSet::from([origin]);
    let mut queue = VecDeque::from([origin]);
    let mut parents = HashMap::from([(origin, None)]);
    while let Some(current) = queue.pop_front() {
        for connected in lights
            .get(&current)
            .ok_or(format!("unknown light {current}"))?
        {
            if !visited.contains(connected) {
                visited.insert(*connected);
                parents.insert(*connected, Some(current));
                queue.push_back(*connected);
            }
            if *connected == target {
                break;
            }
        }
    }
    if !parents.contains_key(&target) {
        return Err(format!("failed to find target {target}"));
    }
    let mut current = target;
    let mut path = Vec::from([current]);
    while let Some(parent) = parents
        .get(&current)
        .ok_or(format!("unknown light {current}"))?
    {
        current = *parent;
        path.push(current);
    }
    path.reverse();
    Ok(path)
}

fn midpoint(path: Vec<usize>) -> Option<usize> {
    path.get(path.len() / 2).copied()
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut lights = input
            .split("\n")
            .map(|raw| {
                let mut it = raw.split("-");
                let light: usize = it
                    .next()
                    .ok_or(format!("failed to parse light {raw}: empty split"))?
                    .parse()
                    .map_err(|error| format!("failed to parse light {raw}: {error}"))?;
                let connections = it
                    .next()
                    .ok_or("failed to parse light {raw}: no '-'")?
                    .split(",")
                    .map(|raw| {
                        raw.parse()
                            .map_err(|error| format!("failed to parse connected light: {error}"))
                    })
                    .collect::<Result<HashSet<usize>, String>>()?;
                Ok::<_, String>((light, connections))
            })
            .collect::<Result<HashMap<_, _>, _>>()?;
        let mut updates = HashMap::new();
        for (light, connections) in lights.iter() {
            for connection in connections {
                let entry = updates.entry(*connection).or_insert(HashSet::new());
                entry.insert(*light);
            }
        }
        for (light, connections) in updates {
            lights
                .entry(light)
                .or_insert(HashSet::new())
                .extend(connections);
        }

        let corners: Vec<usize> = lights
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .map(|(light, _)| *light)
            .collect();
        let [first, second, third, fourth]: [usize; 4] = corners
            .try_into()
            .map_err(|v: Vec<usize>| format!("expected 4 corners, got {}", v.len()))?;

        let first_to_second = shortest_path(&lights, first, second)?;
        let first_to_third = shortest_path(&lights, first, third)?;
        let (first_parallel, second_parallel) = if first_to_second.len() == first_to_third.len() {
            (first_to_second, shortest_path(&lights, third, fourth)?)
        } else if first_to_second.len() > first_to_third.len() {
            (first_to_third, shortest_path(&lights, fourth, second)?)
        } else {
            (first_to_second, shortest_path(&lights, fourth, third)?)
        };
        let first_midpoint =
            midpoint(first_parallel).ok_or("path from first to second corner is empty")?;
        let second_midpoint =
            midpoint(second_parallel).ok_or("path from third to fourth corner is empty")?;
        let midline = shortest_path(&lights, first_midpoint, second_midpoint)?;
        let center = midpoint(midline).ok_or("path between midpoints is empty")?;
        Ok(center.to_string())
    }

    fn second(&self, _input: &str) -> Result<String, String> {
        todo!()
    }
}
