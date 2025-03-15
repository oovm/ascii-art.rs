use crate::errors::{AsciiErrorKind, Result};



/// 图片转字符画的配置
#[derive(Debug, Clone)]
pub struct ImageConfig {
    /// 单元格大小
    pub cell_size: u32,
    /// 输出宽度
    pub width: u32,
    /// 输出高度
    pub height: u32,
    /// 字符集
    pub charset: String,
    /// 字体族
    pub font_family: String,
}

impl Default for ImageConfig {
    fn default() -> Self {
        Self { cell_size: 0, width: 80, height: 40, charset: String::from(" .:-=+*#%@"), font_family: "Arial".to_string() }
    }
}

/// 图片转字符画
#[derive(Debug, Clone)]
pub struct ImageConverter {
    config: ImageConfig,
}

impl ImageConverter {
    /// 创建新的转换器
    pub fn new(config: ImageConfig) -> Self {
        Self { config }
    }

    /// 使用默认配置创建转换器
    pub fn default() -> Self {
        Self { config: ImageConfig::default() }
    }

    /// 将图片转换为字符画
    pub fn convert(&self, image_data: &[u8]) -> Result<String> {
        use image::{ImageBuffer, Luma, DynamicImage, GenericImageView};

        // 加载图片数据
        let img = image::load_from_memory(image_data).map_err(|_| AsciiErrorKind::ImageLoadError)?;

        // 计算目标尺寸
        let (target_width, target_height) = if self.config.cell_size > 0 {
            let aspect_ratio = img.width() as f32 / img.height() as f32;
            let width = self.config.width * self.config.cell_size;
            let height = (width as f32 / aspect_ratio) as u32;
            (width, height)
        } else {
            (self.config.width, self.config.height)
        };

        // 调整图片大小并转换为灰度图
        let resized = img.resize_exact(target_width, target_height, image::imageops::FilterType::Lanczos3);
        let gray_img = resized.to_luma8();

        // 获取字符集
        let chars: Vec<char> = self.config.charset.chars().collect();
        let char_len = chars.len();

        // 转换为字符画
        let mut result = String::new();
        for y in 0..gray_img.height() {
            for x in 0..gray_img.width() {
                let pixel = gray_img.get_pixel(x, y);
                let intensity = pixel[0] as f32 / 255.0;
                let char_index = ((char_len as f32 - 1.0) * intensity) as usize;
                result.push(chars[char_index]);
            }
            result.push('\n');
        }

        Ok(result)
    }
}
