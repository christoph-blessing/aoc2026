use std::collections::HashSet;

use crate::Solvable;

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let unknown_error = || format!("failed to parse button: {value}");
        let parse_error = |error| format!("failed to parse button number: {error}");
        if value == "[oct]" {
            return Ok(Button::Oct);
        }
        if value == "[bksp]" {
            return Ok(Button::Backspace);
        }
        if !value.ends_with("]") {
            return Err(unknown_error());
        }
        if value.starts_with("[*") {
            return Ok(Self::Multiply(
                value
                    .get(2..value.len() - 1)
                    .ok_or(unknown_error())?
                    .parse()
                    .map_err(parse_error)?,
            ));
        }
        if value.starts_with("[/") {
            return Ok(Self::Divide(
                value
                    .get(2..value.len() - 1)
                    .ok_or(unknown_error())?
                    .parse()
                    .map_err(parse_error)?,
            ));
        }
        if !value.starts_with("[") {
            return Err(unknown_error());
        }
        if let Some(index) = value.find("->") {
            let from: usize = value
                .get(1..index)
                .ok_or(unknown_error())?
                .parse()
                .map_err(parse_error)?;
            let to: usize = value
                .get(index + 2..value.len() - 1)
                .ok_or(unknown_error())?
                .parse()
                .map_err(parse_error)?;
            return Ok(Self::Replace(from, to));
        }
        Ok(Self::Append(
            value
                .get(1..value.len() - 1)
                .ok_or(unknown_error())?
                .parse()
                .map_err(parse_error)?,
        ))
    }
}

impl Button {
    fn push(&self, displayed: usize) -> Result<usize, String> {
        let before = displayed;
        let after = match self {
            Self::Append(n) => self.append(displayed, *n),
            Self::Multiply(n) => self.multiply(displayed, *n),
            Self::Divide(n) => self.divide(displayed, *n),
            Self::Replace(from, to) => self.replace(displayed, *from, *to),
            Self::Oct => self.oct(displayed),
            Self::Backspace => self.backspace(displayed),
        }?;
        Ok(if after > 9999 { before } else { after })
    }

    fn append(&self, displayed: usize, number: usize) -> Result<usize, String> {
        if displayed == 0 {
            return Ok(number);
        }
        format!("{}{}", displayed, number)
            .parse()
            .map_err(|error| format!("failed to append {number} to {}: {error}", displayed))
    }

    fn multiply(&self, displayed: usize, number: usize) -> Result<usize, String> {
        displayed.checked_mul(number).ok_or(format!(
            "failed to multiply {number} to {}: overflow",
            displayed
        ))
    }

    fn divide(&self, displayed: usize, number: usize) -> Result<usize, String> {
        Ok(displayed / number)
    }

    fn replace(&self, displayed: usize, from: usize, to: usize) -> Result<usize, String> {
        displayed
            .to_string()
            .replace(from.to_string().as_str(), to.to_string().as_str())
            .parse()
            .map_err(|error| {
                format!(
                    "failed to replace {from} with {to} in {}: {error}",
                    displayed
                )
            })
    }

    fn oct(&self, displayed: usize) -> Result<usize, String> {
        format!("{:o}", displayed)
            .parse()
            .map_err(|error| format!("failed to convert {} to octal: {error}", displayed))
    }

    fn backspace(&self, displayed: usize) -> Result<usize, String> {
        let string = displayed.to_string();
        if string.len() == 1 {
            return Ok(0);
        }
        string
            .get(..string.len() - 1)
            .ok_or(format!(
                "failed to remove rightmost digit from {}: index error",
                displayed
            ))?
            .parse()
            .map_err(|error| {
                format!(
                    "failed to remove rightmost digit from {}: {error}",
                    displayed
                )
            })
    }
}

fn obtainable(buttons: &[Button]) -> Result<Vec<usize>, String> {
    let mut visited: HashSet<usize> = HashSet::new();
    let mut order: Vec<usize> = Vec::new();

    fn visit(
        visited: &mut HashSet<usize>,
        order: &mut Vec<usize>,
        buttons: &[Button],
        before: usize,
    ) -> Result<(), String> {
        visited.insert(before);
        order.push(before);
        for button in buttons {
            let after = button.push(before)?;
            if !visited.contains(&after) {
                visit(visited, order, buttons, after)?;
            }
        }
        Ok(())
    }

    visit(&mut visited, &mut order, buttons, 0)?;
    Ok(order)
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let buttons = input
            .split(" ")
            .map(Button::try_from)
            .collect::<Result<HashSet<Button>, String>>()?;
        let mut numbers = HashSet::new();
        for first_button in buttons.iter() {
            for second_button in buttons.iter() {
                for third_button in buttons.iter() {
                    let mut screen = 0;
                    screen = third_button.push(second_button.push(first_button.push(screen)?)?)?;
                    numbers.insert(screen);
                }
            }
        }
        Ok(numbers.into_iter().sum::<usize>().to_string())
    }

    fn second(&self, input: &str) -> Result<String, String> {
        let buttons = input
            .split(" ")
            .map(Button::try_from)
            .collect::<Result<Vec<Button>, String>>()?;
        let numbers = obtainable(&buttons)?
            .into_iter()
            .collect::<HashSet<usize>>();
        Ok(numbers.into_iter().sum::<usize>().to_string())
    }
}
