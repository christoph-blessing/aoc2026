use std::collections::HashMap;

use crate::Solvable;

fn count_crates(input: &str) -> HashMap<String, i64> {
    let mut counts: HashMap<String, i64> = HashMap::new();
    for id in input.split('\n') {
        match counts.get_mut(id) {
            Some(count) => *count += 1,
            None => _ = counts.insert(id.to_string(), 1),
        }
    }
    counts
}

fn larger_than(x: i64, y: i64) -> bool {
    x > y
}

fn less_than(x: i64, y: i64) -> bool {
    x < y
}

fn pop(
    counts: &mut HashMap<String, i64>,
    comparator: impl Fn(i64, i64) -> bool,
) -> Result<i64, String> {
    let mut current = None;
    for (id, count) in counts.iter_mut() {
        current = match current {
            Some((_, candidate_count)) => {
                if comparator(*count, candidate_count) {
                    Some((id.clone(), *count))
                } else {
                    current
                }
            }
            None => Some((id.clone(), *count)),
        };
    }
    current
        .map(|(id, _)| {
            counts.remove(&id);
            id
        })
        .ok_or("counts is empty".to_string())?
        .parse()
        .map_err(|error| format!("failed to parse string to integer: {error}"))
}

#[derive(Debug)]
pub struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let mut counts = count_crates(input);
        let first = pop(&mut counts, larger_than)?;
        let second = pop(&mut counts, larger_than)?;
        let third = pop(&mut counts, larger_than)?;

        Ok((first * second * third).to_string())
    }

    fn second(&self, input: &str) -> Result<String, String> {
        let mut counts = count_crates(input);
        let first = pop(&mut counts, less_than)?;
        let second = pop(&mut counts, less_than)?;
        let third = pop(&mut counts, less_than)?;

        Ok((first * second * third).to_string())
    }
}
