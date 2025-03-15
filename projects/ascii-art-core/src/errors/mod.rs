use std::{
    error::Error,
    fmt::{Debug, Display, Formatter},
    path::Path,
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

impl AsciiError {
    pub fn io_error(path: &Path, e: std::io::Error) -> Self {
        AsciiErrorKind::IoError { path: path.to_string_lossy().to_string(), message: e.to_string() }.into()
    }
    pub fn custom_error(r#type: impl ToString, message: impl ToString) -> Self {
        AsciiErrorKind::CustomError { r#type: r#type.to_string(), message: message.to_string() }.into()
    }
}



/// The kind of [AsciiError].
#[derive(Debug, Clone)]
pub enum AsciiErrorKind {
    IoError {
        path: String,
        message: String,
    },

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
    CustomError {
        r#type: String,
        message: String,
    },
    /// 未知错误
    UnknownError,
}
