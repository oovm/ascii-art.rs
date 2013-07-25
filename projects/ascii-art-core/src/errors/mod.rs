use std::{
    error::Error,
    fmt::{Debug, Display, Formatter},
};

mod convert;
mod display;

/// The result type of this crate.
pub type Result<T> = std::result::Result<T, AsciiError>;

/// A boxed error kind, wrapping an [AsciiErrorKind].
#[derive(Clone)]
pub struct AsciiError {
    kind: Box<AsciiErrorKind>,
}

/// The kind of [AsciiError].
#[derive(Debug, Copy, Clone)]
pub enum AsciiErrorKind {
    /// An unknown error.
    UnknownError,
}
