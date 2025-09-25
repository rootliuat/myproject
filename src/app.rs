use crate::converter::batch_processor::BatchProcessor;
use crate::ui::{components, styles};
use crate::utils::config::{AppConfig, OutputFormat, ProcessingMode};
use crate::utils::file_utils;
use eframe::egui;
use rfd::FileDialog;
use std::path::Path;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Default)]
pub struct ProgressUpdate {
    pub processed: usize,
    pub failed: usize,
    pub total: usize,
    pub current_file: String,
    pub is_complete: bool,
    pub error_message: Option<String>,
}

pub struct ImageConverterApp {
    config: AppConfig,
    input_path: String,
    output_path: String,
    status_message: String,
    is_error: bool,
    is_processing: bool,
    progress: ProgressUpdate,
    tokio_runtime: tokio::runtime::Runtime,
    progress_receiver: mpsc::UnboundedReceiver<ProgressUpdate>,
    progress_sender: mpsc::UnboundedSender<ProgressUpdate>,
}

impl ImageConverterApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load_or_default();
        let (progress_sender, progress_receiver) = mpsc::unbounded_channel();
        Self {
            input_path: config.default_input_path.clone(),
            output_path: config.default_output_path.clone(),
            config,
            status_message: "欢迎使用图片格式转换工具！".to_string(),
            is_error: false,
            is_processing: false,
            progress: ProgressUpdate::default(),
            tokio_runtime: tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap(),
            progress_receiver,
            progress_sender,
        }
    }

    fn start_processing(&mut self) {
        if self.is_processing { return; }
        if self.input_path.trim().is_empty() || self.output_path.trim().is_empty() {
            self.status_message = "错误：输入和输出路径不能为空".to_string();
            self.is_error = true;
            return;
        }
        self.is_processing = true;
        self.is_error = false;
        self.progress = ProgressUpdate::default();
        self.status_message = "正在准备处理...".to_string();
        let (input_path, output_path, config, progress_sender) = (
            self.input_path.clone().into(),
            self.output_path.clone().into(),
            self.config.clone(),
            self.progress_sender.clone(),
        );
        self.tokio_runtime.spawn(async move {
            BatchProcessor::process_files(
                input_path,
                output_path,
                config.default_target_size,
                config.default_output_format,
                config.default_processing_mode,
                progress_sender,
            ).await;
        });
    }
}

impl eframe::App for ImageConverterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(update) = self.progress_receiver.try_recv() {
            self.progress = update.clone();
            if self.progress.is_complete {
                self.is_processing = false;
                self.status_message = format!("处理完成！成功: {}, 失败: {}.", self.progress.processed, self.progress.failed);
                if let Some(err) = &self.progress.error_message {
                    self.status_message.push_str(&format!(" 出现错误: {}", err));
                    self.is_error = true;
                }
            } else {
                self.status_message = format!("正在处理: {} ({}/{})", self.progress.current_file, self.progress.processed + self.progress.failed + 1, self.progress.total);
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.label(styles::heading_text("图片格式转换与压缩工具"));
                ui.add_space(5.0);
                ui.label(styles::emphasis_text("高效、易用，支持批量处理"));
            });
            ui.add_space(20.0);

            // --- 【借用修复】路径设置 ---
            // 将UI逻辑直接写在这里，避免了复杂的借用传递
            components::parameter_group(ui, "1. 选择路径", |ui| {
                ui.horizontal(|ui| {
                    ui.label("输入路径:");
                    ui.add(egui::TextEdit::singleline(&mut self.input_path).desired_width(ui.available_width() - 80.0));
                    if ui.button("📂 选择").clicked() {
                        let dialog = FileDialog::new();
                        let path = match self.config.default_processing_mode {
                            ProcessingMode::SingleFile => dialog.pick_file(),
                            ProcessingMode::Folder => dialog.pick_folder(),
                        };
                        if let Some(p) = path {
                            self.input_path = p.to_string_lossy().to_string();
                        }
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label("输出路径:");
                    ui.add(egui::TextEdit::singleline(&mut self.output_path).desired_width(ui.available_width() - 80.0));
                    if ui.button("📂 选择").clicked() {
                        if let Some(p) = FileDialog::new().pick_folder() {
                            self.output_path = p.to_string_lossy().to_string();
                        }
                    }
                });
            });

            ui.add_space(15.0);

            components::parameter_group(ui, "2. 设置参数", |ui| {
                ui.horizontal(|ui| {
                    components::number_input_with_unit(ui, "目标大小", &mut self.config.default_target_size, "KB", 10, 10240);
                    ui.add_space(20.0);
                    components::format_selector(ui, "输出格式", &mut self.config.default_output_format, &OutputFormat::all_formats());
                    ui.add_space(20.0);
                    components::format_selector(ui, "处理模式", &mut self.config.default_processing_mode, &ProcessingMode::all_modes());
                });
            });

            ui.add_space(25.0);

            ui.horizontal(|ui| {
                let start_button = ui.add_enabled(!self.is_processing, egui::Button::new(styles::heading_text("🚀 开始转换")).min_size([150.0, 40.0].into()));
                if start_button.clicked() { self.start_processing(); }
                if components::secondary_button(ui, "📂 打开输出文件夹").clicked() {
                    if !self.output_path.is_empty() { let _ = file_utils::open_folder_in_explorer(Path::new(&self.output_path)); }
                }
            });

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);

            if self.is_processing || self.progress.total > 0 {
                let progress_val = if self.progress.total > 0 { (self.progress.processed + self.progress.failed) as f32 / self.progress.total as f32 } else { 0.0 };
                components::progress_bar_with_text(ui, progress_val, &self.status_message);
                ui.add_space(10.0);
                components::statistics_display(ui, self.progress.processed, self.progress.failed, self.progress.total);
            } else {
                components::status_message_area(ui, &self.status_message, self.is_error);
            }
        });

        ctx.request_repaint();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.config.default_input_path = self.input_path.clone();
        self.config.default_output_path = self.output_path.clone();
        if let Err(e) = self.config.save() { log::error!("退出时保存配置失败: {}", e); }
    }
}
