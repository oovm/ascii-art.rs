use crate::errors::{AsciiError, AsciiErrorKind, Result};
use fontdb::Database;
use rusttype::{point, Font, Scale};
use std::sync::OnceLock;

static FONT_DB: OnceLock<Database> = OnceLock::new();

/// 获取字体数据库
fn get_font_db() -> &'static Database {
    FONT_DB.get_or_init(|| {
        let mut db = Database::new();
        db.load_system_fonts();
        db
    })
}

/// 文本转字符画的配置
#[derive(Debug, Clone)]
pub struct TextConfig {
    /// 输出宽度
    pub width: u32,
    /// 输出高度
    pub height: u32,
    /// 字符间距
    pub col_spacing: f32,
    /// 行间距
    pub row_spacing: f32,
    /// 字体族
    pub font_family: String,
}

impl Default for TextConfig {
    fn default() -> Self {
        Self { width: 80, height: 40, col_spacing: 1.0, row_spacing: 1.2, font_family: "".to_string() }
    }
}

/// 文本转字符画
#[derive(Debug, Clone, Default)]
pub struct TextConverter {
    config: TextConfig,
}

impl TextConverter {
    /// 创建新的转换器
    pub fn new(config: TextConfig) -> Self {
        Self { config }
    }
    
    /// 将文本转换为字符画
    pub fn convert(&self, text: &str) -> Result<String> {
        let mut result = String::new();
        let mut current_line = String::new();
        let mut current_width = 0.0;

        for c in text.chars() {
            if c == '\n' {
                result.push_str(&current_line);
                result.push('\n');
                current_line.clear();
                current_width = 0.0;
                continue;
            }

            let char_width = self.char_width(c)?;
            let total_width = char_width * self.config.col_spacing;

            if current_width + total_width > self.config.width as f32 {
                result.push_str(&current_line);
                result.push('\n');
                current_line.clear();
                current_width = 0.0;
            }

            current_line.push(c);
            current_width += total_width;
        }

        if !current_line.is_empty() {
            result.push_str(&current_line);
            result.push('\n');
        }

        Ok(result)
    }

    /// 计算字符的宽度
    fn char_width(&self, c: char) -> Result<f32> {
        let db = get_font_db();
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(&self.config.font_family)],
            ..Default::default()
        };

        let font_id = db.query(&query).ok_or_else(|| {
            AsciiError { kind: Box::new(AsciiErrorKind::CharWidthError) }
        })?;

        let font_data = db.with_face_data(font_id, |data, _| data.to_vec())
            .ok_or_else(|| AsciiError { kind: Box::new(AsciiErrorKind::CharWidthError) })?;

        let font = Font::try_from_vec(font_data)
            .ok_or_else(|| AsciiError { kind: Box::new(AsciiErrorKind::CharWidthError) })?;

        let scale = Scale::uniform(self.config.height as f32);
        let v_metrics = font.v_metrics(scale);
        let offset = point(0.0, v_metrics.ascent);

        let glyph = font.glyph(c).scaled(scale).positioned(offset);
        Ok(glyph.pixel_bounding_box()
            .map(|bb| bb.width() as f32)
            .unwrap_or(0.0))
    }
}
