use std::path::PathBuf;
use ascii_art::AsciiArt;
use clap::Parser;

/// 测试生成图像格式的ASCII艺术
#[test]
fn generate_image_ascii_art() {
    // 构建输入和输出路径
    let input_path = PathBuf::from("tests/Tsunami by Hokusai.jpg");
    let output_path = PathBuf::from("tests/tsunami_hokusai.txt");
    
    // 创建并配置AsciiArt实例
    let cli = AsciiArt::try_parse_from([
        "ascii-art",
        "image",
        "-i", input_path.to_str().unwrap(),
        "-o", output_path.to_str().unwrap(),
        "-w", "120",
        "-h", "60",
        "-f", "png",
    ])
    .expect("Failed to parse command line arguments");
    
    // 执行转换
    let result = cli.run();
    assert!(result.is_ok(), "Failed to generate ASCII art: {:?}", result.err());
    
    // 验证输出文件存在
    assert!(output_path.exists(), "Output file does not exist");
}

/// 测试生成PNG格式的ASCII艺术
#[test]
fn generate_png_ascii_art() {
    // 构建输入和输出路径
    let input_path = PathBuf::from("tests/Tsunami by Hokusai.jpg");
    let output_path = PathBuf::from("output/tsunami_hokusai.png");
    
    // 创建并配置AsciiArt实例
    let cli = AsciiArt::try_parse_from([
        "ascii-art",
        "image",
        "-i", input_path.to_str().unwrap(),
        "-o", output_path.to_str().unwrap(),
        "-w", "120",
        "-h", "60",
        "-f", "png",
    ])
    .expect("Failed to parse command line arguments");
    
    // 执行转换
    let result = cli.run();
    assert!(result.is_ok(), "Failed to generate ASCII art: {:?}", result.err());
    
    // 验证输出文件存在
    assert!(output_path.exists(), "Output file does not exist");
}