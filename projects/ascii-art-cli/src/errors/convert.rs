use ascii_core::{AsciiError, AsciiErrorKind};
use crate::errors::{CliError, CliErrorKind};

impl From<AsciiError> for CliError {
    fn from(err: AsciiError) -> Self {
        match err.kind() {
            AsciiErrorKind::ImageLoadError => {
                CliError::new(CliErrorKind::FileReadError("Failed to load image".to_string()))
            }
            AsciiErrorKind::ImageProcessError => {
                CliError::new(CliErrorKind::UnknownError("Failed to process image".to_string()))
            }
            AsciiErrorKind::TextProcessError => {
                CliError::new(CliErrorKind::UnknownError("Failed to process text".to_string()))
            }
            AsciiErrorKind::CharWidthError => {
                CliError::new(CliErrorKind::UnknownError("Failed to calculate character width".to_string()))
            }
            AsciiErrorKind::OutputError => {
                CliError::new(CliErrorKind::FileWriteError("Failed to write output".to_string()))
            }
            AsciiErrorKind::UnknownError => {
                CliError::new(CliErrorKind::UnknownError("Unknown error".to_string()))
            }
        }
    }
}