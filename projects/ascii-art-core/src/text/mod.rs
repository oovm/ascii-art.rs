use crate::errors::{AsciiError, AsciiErrorKind, Result};
use fontdb::Database;
use ab_glyph::{Font, FontRef, ScaleFont, Point, PxScale};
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

        // 查询字体，如果指定字体不存在，尝试使用系统默认字体
        let font_id = db.query(&query).or_else(|| db.query(&fontdb::Query::default()))
            .ok_or_else(|| AsciiError { kind: Box::new(AsciiErrorKind::CharWidthError) })?;

        let font_data = db.with_face_data(font_id, |data, _| data.to_vec())
            .ok_or_else(|| AsciiError { kind: Box::new(AsciiErrorKind::CharWidthError) })?;

        // 使用ab_glyph加载字体
        let font = FontRef::try_from_slice(&font_data)
            .map_err(|_| AsciiError { kind: Box::new(AsciiErrorKind::CharWidthError) })?;

        // 设置字体大小
        let px_scale = PxScale::from(self.config.height as f32);
        
        // 获取字形并计算宽度
        let scaled_font = font.as_scaled(px_scale);
        let glyph = scaled_font.scaled_glyph(c);
        let h_advance = scaled_font.h_advance(glyph.id);
        
        // 如果有轮廓，使用轮廓宽度；否则使用水平前进值
        let width = if let Some(outlined) = scaled_font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            bounds.width()
        } else {
            h_advance
        };
        
        Ok(width)
    }
}
