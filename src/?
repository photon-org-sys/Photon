use std::fmt;

#[derive(Debug, Clone)]
pub struct PhotonError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl PhotonError {
    pub fn new(
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            message: message.into(),
            line,
            column,
        }
    }
}

impl fmt::Display for PhotonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Error at line {}, column {}: {}",
            self.line,
            self.column,
            self.message
        )
    }
}

impl std::error::Error for PhotonError {}
