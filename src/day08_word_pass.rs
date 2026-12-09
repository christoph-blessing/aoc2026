use crate::Solvable;

#[derive(Debug)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl TryFrom<&str> for Password {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<_> = value.split("\n").collect();
        let (raw_seed, raw_start, raw_length) = match parts.as_slice() {
            [seed, start, length] => (seed, start, length),
            _ => {
                return Err(format!(
                    "failed to parse password {value}: unexpected structure"
                ));
            }
        };

        let seed_parts: Vec<_> = raw_seed.split(": ").collect();
        let seed = match seed_parts.as_slice() {
            ["Seed", seed] => seed.to_string(),
            _ => {
                return Err(format!(
                    "failed to parse seed of password {value}: unexpected structure"
                ));
            }
        };

        let start_parts: Vec<_> = raw_start.split(": ").collect();
        let start = match start_parts.as_slice() {
            ["Password start", start] => start
                .parse::<usize>()
                .map_err(|error| format!("failed to parse start of password {value}: {error}"))?,
            _ => {
                return Err(format!(
                    "failed to parse start of password {value}: unexpected structure"
                ));
            }
        };

        let length_parts: Vec<_> = raw_length.split(": ").collect();
        let length = match length_parts.as_slice() {
            ["Password length", length] => length
                .parse::<usize>()
                .map_err(|error| format!("failed to parse length of password {value}: {error}"))?,
            _ => {
                return Err(format!(
                    "failed to parse length of password {value}: unexpected structure"
                ));
            }
        };

        Ok(Self {
            seed,
            start: start - 1,
            length,
        })
    }
}

impl Password {
    fn read(&self) -> Result<String, String> {
        let end = self.start + self.length;
        let mut seed = self.seed.clone();
        let mut step = 1;
        while seed.len() <= end {
            let copy = seed
                .get(step - 1..step - 1 + step)
                .ok_or("failed to get substring from seed")?;
            let mut copy_chars: Vec<_> = copy.chars().collect();
            copy_chars.reverse();
            seed.extend(copy_chars);
            step += 1;
        }
        let password = seed
            .get(self.start..end)
            .ok_or("failed to get password from seed")?
            .to_string();
        Ok(password)
    }
}

#[derive(Debug)]
pub(crate) struct Puzzle;

impl Solvable for Puzzle {
    fn first(&self, input: &str) -> Result<String, String> {
        let password = Password::try_from(input)?;
        password.read()
    }

    fn second(&self, _input: &str) -> Result<String, String> {
        todo!()
    }
}
