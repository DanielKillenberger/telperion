//! Zero-cost `/space` stub when `legacy-space` is disabled (e.g. `telperion-wasm`,
//! `fn-385.2`). Accepts and ignores any optional `"space"` wire object for backwards
//! compatibility while emitting no `/space/ages/*` tables.

pub const PREFIX: &str = "/space/";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    Number(f64),
    Switch(bool),
    Never,
}

impl Cell {
    pub fn of(line: &super::grammar::Line) -> Self {
        use super::grammar::Form;
        match line.form {
            Form::Whole | Form::Real => Self::Number(line.number()),
            Form::Switch => Self::Switch(line.number() != 0.0),
            Form::Never => Self::Never,
        }
    }

    pub fn text(self) -> String {
        match self {
            Self::Number(v) => format!("{v:?}"),
            Self::Switch(b) => b.to_string(),
            Self::Never => "never".into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Space;

pub fn holds(path: &str) -> bool {
    path.starts_with(PREFIX)
}

pub fn read<'a>(_: impl IntoIterator<Item = (&'a str, Cell)>) -> Result<Space, String> {
    Ok(Space)
}

pub fn rows(_: &Space) -> Result<Vec<(String, Cell)>, String> {
    Ok(Vec::new())
}
