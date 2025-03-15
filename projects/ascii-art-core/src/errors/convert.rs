use super::*;
use image::ImageError;

impl From<AsciiErrorKind> for AsciiError {
    fn from(value: AsciiErrorKind) -> Self {
        Self { kind: Box::new(value) }
    }
}

impl From<std::io::Error> for AsciiError {
    #[track_caller]
    fn from(e: std::io::Error) -> Self {
        let location = std::panic::Location::caller();
        AsciiErrorKind::IoError { path: location.to_string(), message: e.to_string() }.into()
    }
}

impl From<ImageError> for AsciiError {
    fn from(e: ImageError) -> Self {
        AsciiErrorKind::ImageLoadError.into()
    }
}
