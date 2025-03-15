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
    pub(crate) kind: Box<AsciiErrorKind>,
}

/// The kind of [AsciiError].
#[derive(Debug, Copy, Clone)]
pub enum AsciiErrorKind {
    /// 图片加载失败
    ImageLoadError,
    /// 图片处理失败
    ImageProcessError,
    /// 文本处理错误
    TextProcessError,
    /// 字符宽度计算错误
    CharWidthError,
    /// 输出错误
    OutputError,
    /// 未知错误
    UnknownError,
}

