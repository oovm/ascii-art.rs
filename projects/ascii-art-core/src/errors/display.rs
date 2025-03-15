use super::*;

impl Error for AsciiError {}

impl Debug for AsciiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&self.kind, f)
    }
}

impl Display for AsciiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.kind, f)
    }
}

impl Display for AsciiErrorKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AsciiErrorKind::UnknownError => {
                write!(f, "UnknownError")
            }
            AsciiErrorKind::ImageLoadError => {
                write!(f, "ImageLoadError")
            }
            AsciiErrorKind::ImageProcessError => {
                write!(f, "ImageProcessError")
            }
            AsciiErrorKind::TextProcessError => {
                write!(f, "TextProcessError")
            }
            AsciiErrorKind::CharWidthError => {
                write!(f, "CharWidthError")
            }
            AsciiErrorKind::OutputError => {
                write!(f, "OutputError")
            }
            AsciiErrorKind::IoError { path, message } => {
                write!(f, "IoError: {}\nat {}", message, path)
            }
            AsciiErrorKind::CustomError { r#type, message } => {
                    write!(f, "CustomError: {}\n{}", r#type, message)
            }
        }
    }
}
