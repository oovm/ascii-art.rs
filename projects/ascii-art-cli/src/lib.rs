use ascii_core::{AsciiError, ImageConfig, ImageConverter, TextConfig, TextConverter};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

pub use ascii_core::Result;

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
        /// 输出格式 (txt 或 png)
        #[arg(short, long, default_value = "txt")]
        format: String,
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
    /// 生成PNG格式的ASCII艺术
    fn generate_png_ascii_art(&self, ascii_art: &str, output_path: &PathBuf, width: u32, height: u32) -> Result<()> {
        use image::{Rgb, RgbImage};
        use rusttype::{Font, Scale};
        
        // 创建一个新的RGB图像
        let mut img = RgbImage::new(width * 10, height * 20); // 根据字符数量和字体大小调整图像尺寸
        
        // 设置背景色为白色
        for pixel in img.pixels_mut() {
            *pixel = Rgb([255, 255, 255]);
        }
        
        // 加载字体
        let font_data = include_bytes!("../../../assets/DejaVuSansMono.ttf");
        let font = match Font::try_from_bytes(font_data as &[u8]) {
            Some(s) => {s}  None => {Err(AsciiError::io_error())}
        };
        
        // 设置字体大小
        let scale = Scale::uniform(15.0);
        
        // 绘制ASCII字符
        let mut y = 10.0;
        for line in ascii_art.lines() {
            let mut x = 10.0;
            for c in line.chars() {
                // 绘制字符
                imageproc::drawing::draw_text_mut(
                    &mut img,
                    Rgb([0, 0, 0]),
                    x as i32,
                    y as i32,
                    scale,
                    &font,
                    &c.to_string(),
                );
                x += 10.0; // 字符间距
            }
            y += 20.0; // 行间距
        }
        
        // 保存图像
        img.save(output_path)?;
        
        Ok(())
    }
    
    pub fn run(self) -> Result<()> {
        match self.command {
            Commands::Image { input, output, width, height, format } => {
                // 读取输入图片文件
                let image_data = std::fs::read(&input)?;
                
                // 创建转换器并设置配置
                let renderer = ImageConverter::new(ImageConfig {
                    cell_size: 0,
                    width,
                    height,
                    charset: " .:-=+*#%@".to_string(),
                    font_family: "Arial".to_string(),
                });
                
                // 转换图片为ASCII字符画
                let ascii_art = renderer.convert(&image_data)
                    .map_err(|e| e.into())?;
                
                // 处理输出
                match output {
                    Some(path) => {
                        // 确保输出目录存在
                        if let Some(parent) = path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        
                        // 根据文件扩展名或format参数确定输出格式
                        let format = if format.to_lowercase() == "png" || path.extension().map_or(false, |ext| ext == "png") {
                            "png"
                        } else {
                            "txt"
                        };
                        
                        if format == "png" {
                            // 生成PNG格式的ASCII艺术
                            self.generate_png_ascii_art(&ascii_art, &path, width, height)?
                        } else {
                            // 写入文本文件
                            std::fs::write(&path, ascii_art)
                                .map_err(|e| CliError::new(CliErrorKind::FileWriteError(format!("无法写入输出文件: {}", e))))?;
                        }
                        
                        println!("ASCII字符画已保存到: {}", path.display());
                    }
                    None => {
                        // 直接输出到控制台
                        println!("{}", ascii_art);
                    }
                }
                
                Ok(())
            }
            Commands::Text { input, output, width, height, spacing, line_spacing } => {
                // 读取输入文本文件
                let text = std::fs::read_to_string(&input)?;
                
                // 创建转换器并设置配置
                let renderer = TextConverter::new(TextConfig {
                    width,
                    height,
                    col_spacing: spacing,
                    row_spacing: line_spacing,
                    font_family: "Arial".to_string(),
                });
                
                // 转换文本为ASCII字符画
                let ascii_art = renderer.convert(&text)
                    .map_err(|e| e.into())?;
                
                // 处理输出
                match output {
                    Some(path) => {
                        // 确保输出目录存在
                        if let Some(parent) = path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        
                        // 写入文件
                        std::fs::write(&path, ascii_art)?;
                        
                        println!("ASCII字符画已保存到: {}", path.display());
                    }
                    None => {
                        // 直接输出到控制台
                        println!("{}", ascii_art);
                    }
                }
                
                Ok(())
            }
        }
    }
}
