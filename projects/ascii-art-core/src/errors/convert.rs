use super::*;

impl From<AsciiErrorKind> for AsciiError {
    fn from(value: AsciiErrorKind) -> Self {
        Self {
            kind: Box::new(value),
        }
    }
}