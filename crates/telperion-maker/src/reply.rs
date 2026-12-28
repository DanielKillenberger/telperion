//! Why something asked of the maker or the harness was not done.
use serde_json::Value;

/// Why a command stopped without doing what was asked.
#[derive(Debug)]
pub enum Stop {
    /// Exit 1: the input was understood and refused.
    Refused(Refusal),
    /// Exit 2: the command line was not understood.
    Usage(String),
}

/// One refusal, as `{"code","path","message","admits"}`.
#[derive(Debug)]
pub struct Refusal {
    pub code: &'static str,
    /// The row or file refused, where one was.
    pub path: Option<String>,
    pub message: String,
    /// What would have been admitted in its place, where that can be said.
    pub admits: Value,
    /// The iteration a refused build was recorded as.
    pub iter: Option<u64>,
}

impl Refusal {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            path: None,
            message: message.into(),
            admits: Value::Null,
            iter: None,
        }
    }
    pub fn at(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
    pub fn admits(mut self, admits: impl Into<Value>) -> Self {
        self.admits = admits.into();
        self
    }
    pub fn recorded(mut self, iter: u64) -> Self {
        self.iter = Some(iter);
        self
    }
}

impl From<Refusal> for Stop {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// A refusal with no path: `refuse("no-session", "...")`.
pub fn refuse(code: &'static str, message: impl Into<String>) -> Stop {
    Refusal::new(code, message).into()
}
