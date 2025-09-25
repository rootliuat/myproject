use anyhow::{anyhow, Context, Result};
use image::{codecs::jpeg::JpegEncoder, DynamicImage, ImageFormat};
use std::io::Cursor;
use std::path::Path;

/// 核心函数：压缩图像并保存到文件
pub fn compress_and_save(
    image: &DynamicImage,
    output_path: &Path,
    target_kb: u32,
    format: ImageFormat,
) -> Result<()> {
    let target_bytes = target_kb as usize * 1024;

    let compressed_data = match format {
        ImageFormat::Jpeg => compress_jpeg(image, target_bytes)?,
        ImageFormat::Png => compress_png(image)?,
        _ => return Err(anyhow!("不支持的输出格式: {:?}", format)),
    };

    std::fs::write(output_path, compressed_data)
        .with_context(|| format!("无法写入文件到 '{}'", output_path.display()))?;

    Ok(())
}

/// 智能压缩JPEG：结合质量调整和图像缩放
fn compress_jpeg(image: &DynamicImage, target_bytes: usize) -> Result<Vec<u8>> {
    let mut working_image = image.clone();
    let mut scale = 1.0;

    // 循环尝试：先在当前尺寸下找最佳质量，如果不行，就缩小图片再试
    for _ in 0..5 { // 最多尝试缩小5次
        if let Ok(data) = find_best_quality(&working_image, target_bytes) {
            return Ok(data); // 成功找到满足大小的图片
        }

        // 如果找不到，将图片尺寸缩小10%
        scale *= 0.9;
        let new_width = (image.width() as f32 * scale).round() as u32;
        let new_height = (image.height() as f32 * scale).round() as u32;

        // 如果图片太小了就停止
        if new_width < 100 || new_height < 100 {
            break;
        }
        working_image = image.resize_exact(new_width, new_height, image::imageops::FilterType::Lanczos3);
    }
    
    Err(anyhow!("无法将图片压缩到目标大小。请尝试更大的目标大小。"))
}

/// 在指定尺寸下，通过二分法查找最接近目标大小的最佳压缩质量
fn find_best_quality(image: &DynamicImage, target_bytes: usize) -> Result<Vec<u8>> {
    let mut min_quality = 1u8;
    let mut max_quality = 100u8;
    let mut best_image_data: Option<Vec<u8>> = None;

    for _ in 0..7 { // 7次迭代足以找到较优解
        if min_quality > max_quality { break; }
        let quality = (min_quality + max_quality) / 2;
        if quality == 0 { break; }

        let mut buffer = Cursor::new(Vec::new());
        let mut encoder = JpegEncoder::new_with_quality(&mut buffer, quality);
        encoder.encode_image(image)?;
        let current_size = buffer.get_ref().len();

        if current_size <= target_bytes {
            best_image_data = Some(buffer.into_inner());
            min_quality = quality + 1;
        } else {
            max_quality = quality - 1;
        }
    }

    best_image_data.ok_or_else(|| anyhow!("当前尺寸下找不到合适的压缩质量"))
}

/// 压缩PNG
fn compress_png(image: &DynamicImage) -> Result<Vec<u8>> {
    let mut buffer = Cursor::new(Vec::new());
    image
        .write_to(&mut buffer, ImageFormat::Png)
        .context("编码PNG失败")?;
    Ok(buffer.into_inner())
}
