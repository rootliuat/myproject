use crate::app::ProgressUpdate;
use crate::converter::{image_converter, pdf_converter};
use crate::utils::config::{OutputFormat, ProcessingMode};
use crate::utils::file_utils::get_files_in_directory;
use anyhow::Result;
use image::ImageFormat as InnerImageFormat;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::mpsc;

pub struct BatchProcessor;

impl BatchProcessor {
    pub async fn process_files(
        input_path: PathBuf,
        output_dir: PathBuf,
        target_size_kb: u32,
        output_format: OutputFormat,
        mode: ProcessingMode,
        progress_sender: mpsc::UnboundedSender<ProgressUpdate>,
    ) {
        tokio::task::spawn_blocking(move || {
            let result = Self::run_conversion(
                input_path,
                output_dir,
                target_size_kb,
                output_format,
                mode,
                &progress_sender,
            );
            if let Err(e) = result {
                let _ = progress_sender.send(ProgressUpdate {
                    is_complete: true,
                    error_message: Some(format!("处理失败: {}", e)),
                    ..Default::default()
                });
            }
        })
        .await
        .ok();
    }

    fn run_conversion(
        input_path: PathBuf,
        output_dir: PathBuf,
        target_size_kb: u32,
        output_format: OutputFormat,
        mode: ProcessingMode,
        progress_sender: &mpsc::UnboundedSender<ProgressUpdate>,
    ) -> Result<()> {
        let files_to_process = match mode {
            ProcessingMode::SingleFile => vec![input_path],
            ProcessingMode::Folder => get_files_in_directory(&input_path)?,
        };

        if files_to_process.is_empty() {
            let _ = progress_sender.send(ProgressUpdate { is_complete: true, ..Default::default() });
            return Ok(());
        }

        // --- 1. 预扫描以获取准确的总任务数（即总输出图片数） ---
        let _ = progress_sender.send(ProgressUpdate {
            current_file: "正在计算总任务数...".to_string(),
            ..Default::default()
        });
        let total_tasks: usize = files_to_process.par_iter().map(|path| {
            if path.extension().map_or(false, |e| e == "pdf") {
                pdf_converter::get_pdf_page_count(path).unwrap_or(1) // 如果获取页数失败，算作1个任务
            } else {
                1
            }
        }).sum();
        
        let _ = progress_sender.send(ProgressUpdate { total: total_tasks, ..Default::default() });

        if total_tasks == 0 {
            let _ = progress_sender.send(ProgressUpdate { is_complete: true, total: 0, ..Default::default() });
            return Ok(());
        }

        let processed_tasks = AtomicUsize::new(0);
        let failed_tasks = AtomicUsize::new(0);

        let inner_output_format = match output_format {
            OutputFormat::Jpeg => InnerImageFormat::Jpeg,
            OutputFormat::Png => InnerImageFormat::Png,
        };

        // --- 2. 并行处理所有文件 ---
        files_to_process.par_iter().for_each(|file_path| {
            let result = if file_path.extension().map_or(false, |e| e == "pdf") {
                Self::process_pdf(file_path, &output_dir, target_size_kb, inner_output_format, progress_sender, total_tasks, &processed_tasks, &failed_tasks)
            } else {
                Self::process_image(file_path, &output_dir, target_size_kb, inner_output_format, progress_sender, total_tasks, &processed_tasks, &failed_tasks)
            };
            
            if result.is_err() {
                 let tasks_in_file = if file_path.extension().map_or(false, |e| e == "pdf") {
                     pdf_converter::get_pdf_page_count(file_path).unwrap_or(1)
                 } else { 1 };
                 failed_tasks.fetch_add(tasks_in_file, Ordering::SeqCst);
            }
        });

        // --- 3. 发送最终的完成信号 ---
        let _ = progress_sender.send(ProgressUpdate {
            processed: processed_tasks.load(Ordering::SeqCst),
            failed: failed_tasks.load(Ordering::SeqCst),
            total: total_tasks,
            is_complete: true,
            ..Default::default()
        });

        Ok(())
    }

    fn process_pdf(
        input_path: &Path,
        output_dir: &Path,
        target_size_kb: u32,
        format: InnerImageFormat,
        progress_sender: &mpsc::UnboundedSender<ProgressUpdate>,
        total_tasks: usize,
        processed_tasks: &AtomicUsize,
        failed_tasks: &AtomicUsize,
    ) -> Result<()> {
        let images = pdf_converter::convert_pdf_to_images(input_path, 150.0)?;
        let pdf_stem = input_path.file_stem().unwrap().to_string_lossy();

        images.par_iter().enumerate().for_each(|(i, image)| {
            let output_filename = format!("{}_page_{}.{}", pdf_stem, i + 1, format.extensions_str()[0]);
            let output_path = output_dir.join(output_filename);
            
            if image_converter::compress_and_save(image, &output_path, target_size_kb, format).is_ok() {
                processed_tasks.fetch_add(1, Ordering::SeqCst);
            } else {
                failed_tasks.fetch_add(1, Ordering::SeqCst);
            }

            let _ = progress_sender.send(ProgressUpdate {
                processed: processed_tasks.load(Ordering::SeqCst),
                failed: failed_tasks.load(Ordering::SeqCst),
                total: total_tasks,
                current_file: format!("{} (第 {} 页)", input_path.to_string_lossy(), i + 1),
                ..Default::default()
            });
        });
        Ok(())
    }

    fn process_image(
        input_path: &Path,
        output_dir: &Path,
        target_size_kb: u32,
        format: InnerImageFormat,
        progress_sender: &mpsc::UnboundedSender<ProgressUpdate>,
        total_tasks: usize,
        processed_tasks: &AtomicUsize,
        failed_tasks: &AtomicUsize,
    ) -> Result<()> {
        let image = image::open(input_path)?;
        let output_filename = input_path.file_name().unwrap();
        let output_path = output_dir.join(output_filename).with_extension(format.extensions_str()[0]);
        image_converter::compress_and_save(&image, &output_path, target_size_kb, format)?;
        processed_tasks.fetch_add(1, Ordering::SeqCst);

        let _ = progress_sender.send(ProgressUpdate {
            processed: processed_tasks.load(Ordering::SeqCst),
            failed: failed_tasks.load(Ordering::SeqCst),
            total: total_tasks,
            current_file: input_path.to_string_lossy().to_string(),
            ..Default::default()
        });
        Ok(())
    }
}
