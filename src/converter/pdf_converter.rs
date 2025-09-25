use anyhow::{anyhow, Context, Result};
use image::DynamicImage;
use pdfium_render::prelude::*;
use std::path::Path; // --- 【API修复】引入 Path 类型 ---

/// 将PDF文件转换为一系列图像。
pub fn convert_pdf_to_images(
    pdf_path: &Path,
    dpi: f32,
) -> Result<Vec<DynamicImage>> {
    // --- 【线程安全修复】在函数内部创建 Pdfium 实例，确保线程安全 ---
    // 1. 获取库的绑定
    let bindings = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
        .or_else(|_| Pdfium::bind_to_system_library())
        .context("初始化 PDFium 库失败。请确保 pdfium 动态链接库 (如 pdfium.dll) 与程序在同一目录，或位于系统库路径中。")?;
    
    // 2. 使用绑定来创建一个 Pdfium 实例
    let pdfium = Pdfium::new(bindings);

    // 加载 PDF 文档
    let document = pdfium.load_pdf_from_file(pdf_path, None)
        .map_err(|e| anyhow!("无法加载PDF文件 '{}': {}", pdf_path.display(), e))?;

    let render_config = PdfRenderConfig::new()
        .scale_page_by_factor(dpi / 72.0);

    let images: Vec<DynamicImage> = document
        .pages()
        .iter()
        .map(|page| -> Result<DynamicImage> {
            Ok(page.render_with_config(&render_config)?.as_image())
        })
        .collect::<Result<Vec<_>>>()
        .context("渲染PDF页面时发生错误")?;

    if images.is_empty() {
        Err(anyhow!("PDF文件 '{}' 中没有可渲染的页面。", pdf_path.display()))
    } else {
        Ok(images)
    }
}

/// 快速获取PDF文件的总页数
pub fn get_pdf_page_count(pdf_path: &Path) -> Result<usize> {
    // --- 【线程安全修复】同样在函数内部创建独立的 Pdfium 实例 ---
    let bindings = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
        .or_else(|_| Pdfium::bind_to_system_library())
        .context("初始化 PDFium 库失败")?;
    let pdfium = Pdfium::new(bindings);
    
    let document = pdfium.load_pdf_from_file(pdf_path, None)
        .map_err(|e| anyhow!("无法加载PDF文件 '{}': {}", pdf_path.display(), e))?;
    
    // --- 【类型修复】将 u16 转换为 usize ---
    Ok(document.pages().len().into())
}