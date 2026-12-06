use std::collections::{HashMap, HashSet};

use crate::Solvable;

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<i64, String> {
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
        for (light, connections) in lights {
            if connections.len() == 2 {
                println!("{light:?}");
            }
        }

        todo!()
    }

    fn second(&self, input: &str) -> Result<i64, String> {
        todo!()
    }
}
