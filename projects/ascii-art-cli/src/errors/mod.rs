use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum CliErrorKind {
    /// 参数解析错误
    ArgParseError(String),
    /// 文件读取错误
    FileReadError(String),
    /// 文件写入错误
    FileWriteError(String),
    /// 未知错误
    UnknownError(String),
}

#[derive(Debug)]
pub struct CliError {
    kind: CliErrorKind,
}

impl CliError {
    pub fn new(kind: CliErrorKind) -> Self {
        Self { kind }
    }

    pub fn kind(&self) -> &CliErrorKind {
        &self.kind
    }
}

impl Display for CliError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            CliErrorKind::ArgParseError(msg) => write!(f, "Argument parse error: {}", msg),
            CliErrorKind::FileReadError(msg) => write!(f, "File read error: {}", msg),
            CliErrorKind::FileWriteError(msg) => write!(f, "File write error: {}", msg),
            CliErrorKind::UnknownError(msg) => write!(f, "Unknown error: {}", msg),
        }
    }
}

impl std::error::Error for CliError {}

pub type Result<T> = std::result::Result<T, CliError>;