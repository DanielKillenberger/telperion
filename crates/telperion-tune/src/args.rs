//! The command line: a command, its positionals and its `--flag value`
//! options, read without judging what any of them means.
use crate::reply::Stop;

/// Options that stand alone, with no value after them.
const SWITCHES: [&str; 7] = [
    "--metrics-only",
    "--dry-run",
    "--aim",
    "--gap",
    "--short",
    "--learn",
    "--host",
];

#[derive(Debug, Default)]
pub struct Args {
    pub positional: Vec<String>,
    options: Vec<(String, Option<String>)>,
}

impl Args {
    pub fn parse(words: impl Iterator<Item = String>) -> Result<Self, Stop> {
        let mut args = Self::default();
        let mut words = words.peekable();
        while let Some(word) = words.next() {
            if !word.starts_with("--") {
                args.positional.push(word);
            } else if SWITCHES.contains(&word.as_str()) {
                args.options.push((word, None));
            } else {
                let value = words
                    .next_if(|next| !next.starts_with("--"))
                    .ok_or_else(|| Stop::Usage(format!("{word} needs a value")))?;
                args.options.push((word, Some(value)));
            }
        }
        Ok(args)
    }

    /// Takes `option` and its value out of the line.
    pub fn take(&mut self, option: &str) -> Option<String> {
        let at = self.options.iter().position(|(o, _)| o == option)?;
        self.options.remove(at).1
    }

    /// Refuses an option the command does not take.
    pub fn only(&self, known: &[&str]) -> Result<(), Stop> {
        match self
            .options
            .iter()
            .find(|(o, _)| !known.contains(&o.as_str()))
        {
            Some((option, _)) => Err(Stop::Usage(format!("unknown option {option}"))),
            None => Ok(()),
        }
    }

    /// The positional at `index`, named in the usage error when missing.
    pub fn at(&self, index: usize, what: &str) -> Result<&str, Stop> {
        self.positional
            .get(index)
            .map(String::as_str)
            .ok_or_else(|| Stop::Usage(format!("missing {what}")))
    }

    /// The last value given for `option`.
    pub fn value(&self, option: &str) -> Option<&str> {
        self.all(option).last().copied()
    }

    /// Every value given for `option`, in order.
    pub fn all(&self, option: &str) -> Vec<&str> {
        self.options
            .iter()
            .filter(|(o, _)| o == option)
            .filter_map(|(_, v)| v.as_deref())
            .collect()
    }

    pub fn has(&self, switch: &str) -> bool {
        self.options.iter().any(|(o, _)| o == switch)
    }

    /// `option`'s value as a whole number.
    pub fn number(&self, option: &str) -> Result<Option<u64>, Stop> {
        self.value(option)
            .map(|text| {
                text.parse()
                    .map_err(|_| Stop::Usage(format!("{option} wants a whole number, not {text}")))
            })
            .transpose()
    }
}
