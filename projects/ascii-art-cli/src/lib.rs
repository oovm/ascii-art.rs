mod errors;

use std::path::PathBuf;
use clap::{Parser, Subcommand};

pub use crate::errors::{CliError, CliErrorKind, Result};

#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct AsciiArt {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 将图片转换为字符画
    Image {
        /// 输入文件路径
        #[arg(short, long)]
        input: PathBuf,
        /// 输出文件路径
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// 输出宽度
        #[arg(short, long, default_value = "80")]
        width: u32,
        /// 输出高度
        #[arg(short, long, default_value = "40")]
        height: u32,
    },
    /// 将文本转换为字符画
    Text {
        /// 输入文件路径
        #[arg(short, long)]
        input: PathBuf,
        /// 输出文件路径
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// 输出宽度
        #[arg(short, long, default_value = "80")]
        width: u32,
        /// 输出高度
        #[arg(short, long, default_value = "40")]
        height: u32,
        /// 字符间距
        #[arg(short, long, default_value = "1.0")]
        spacing: f32,
        /// 行间距
        #[arg(long, default_value = "1.2")]
        line_spacing: f32,
    },
}

impl AsciiArt {
    pub fn run() -> Result<()> {
        let cli = Self::parse();
        match cli.command {
            Commands::Image { input, output, width, height } => {
                // TODO: 实现图片转换逻辑
                Ok(())
            },
            Commands::Text { input, output, width, height, spacing, line_spacing } => {
                // TODO: 实现文本转换逻辑
                Ok(())
            },
        }
    }
}
