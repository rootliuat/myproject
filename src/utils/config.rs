use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 应用程序配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 默认输入路径
    pub default_input_path: String,
    /// 默认输出路径
    pub default_output_path: String,
    /// 默认目标文件大小（KB）
    pub default_target_size: u32,
    /// 默认输出格式
    pub default_output_format: OutputFormat,
    /// 默认处理模式
    pub default_processing_mode: ProcessingMode,
    /// 窗口设置
    pub window_settings: WindowSettings,
    /// 高级设置
    pub advanced_settings: AdvancedSettings,
}

/// 输出格式配置
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OutputFormat {
    Jpeg,
    Png,
}

/// 处理模式配置
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProcessingMode {
    SingleFile,
    Folder,
}

/// 窗口设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSettings {
    /// 窗口宽度
    pub width: f32,
    /// 窗口高度
    pub height: f32,
    /// 是否最大化
    pub maximized: bool,
    /// 窗口位置
    pub position: Option<(f32, f32)>,
}

/// 高级设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedSettings {
    /// JPEG质量范围
    pub jpeg_quality_range: (u8, u8),
    /// PNG压缩级别
    pub png_compression_level: u8,
    /// PDF渲染DPI
    pub pdf_render_dpi: f32,
    /// 最大并发处理数量
    pub max_concurrent_jobs: usize,
    /// 是否保留原始文件
    pub keep_original_files: bool,
    /// 是否显示详细进度
    pub show_detailed_progress: bool,
    /// 自动打开输出文件夹
    pub auto_open_output_folder: bool,
}

/// 获取应用程序数据目录
fn get_app_data_dir() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("ImageConverter");
    path
}

/// 获取默认输出路径字符串
fn get_default_output_path() -> String {
    let mut output_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    output_dir.push("output");
    output_dir.to_string_lossy().to_string()
}


impl Default for AppConfig {
    fn default() -> Self {
        Self {
            default_input_path: String::new(),
            default_output_path: get_default_output_path(),
            default_target_size: 400,
            default_output_format: OutputFormat::Jpeg,
            default_processing_mode: ProcessingMode::SingleFile,
            window_settings: WindowSettings::default(),
            advanced_settings: AdvancedSettings::default(),
        }
    }
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            width: 800.0,
            height: 600.0,
            maximized: false,
            position: None,
        }
    }
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            jpeg_quality_range: (10, 95),
            png_compression_level: 6,
            pdf_render_dpi: 150.0,
            max_concurrent_jobs: 4,
            keep_original_files: true,
            show_detailed_progress: true,
            auto_open_output_folder: false,
        }
    }
}

impl AppConfig {
    /// 从文件加载配置
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(path.as_ref())
            .with_context(|| format!("无法读取配置文件: {}", path.as_ref().display()))?;

        let config: AppConfig =
            serde_json::from_str(&content).with_context(|| "无法解析配置文件")?;

        Ok(config)
    }

    /// 保存配置到文件
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let content = serde_json::to_string_pretty(self).with_context(|| "无法序列化配置")?;

        // 确保配置文件目录存在
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("无法创建配置目录: {}", parent.display()))?;
        }

        std::fs::write(path.as_ref(), content)
            .with_context(|| format!("无法写入配置文件: {}", path.as_ref().display()))?;

        Ok(())
    }

    /// 获取配置文件路径
    pub fn get_config_path() -> PathBuf {
        let mut config_dir = get_app_data_dir();
        config_dir.push("config.json");
        config_dir
    }

    /// 加载或创建默认配置
    pub fn load_or_default() -> Self {
        let config_path = Self::get_config_path();

        if config_path.exists() {
            match Self::load_from_file(&config_path) {
                Ok(config) => {
                    println!("已加载配置文件: {}", config_path.display());
                    config
                }
                Err(e) => {
                    eprintln!("加载配置文件失败: {}，使用默认配置", e);
                    Self::default()
                }
            }
        } else {
            println!("配置文件不存在，使用默认配置");
            Self::default()
        }
    }

    /// 保存当前配置
    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path();
        self.save_to_file(config_path)
    }

    /// 重置为默认配置
    pub fn reset_to_default(&mut self) {
        *self = Self::default();
    }

    /// 验证配置的有效性
    pub fn validate(&self) -> Result<()> {
        // 验证目标大小范围
        if self.default_target_size < 10 || self.default_target_size > 10240 {
            anyhow::bail!("目标文件大小必须在10KB到10MB之间");
        }

        // 验证质量范围
        let (min_quality, max_quality) = self.advanced_settings.jpeg_quality_range;
        if min_quality >= max_quality || min_quality < 1 || max_quality > 100 {
            anyhow::bail!("JPEG质量范围设置无效");
        }

        // 验证PNG压缩级别
        if self.advanced_settings.png_compression_level > 9 {
            anyhow::bail!("PNG压缩级别必须在0-9之间");
        }

        // 验证PDF DPI
        if self.advanced_settings.pdf_render_dpi < 72.0
            || self.advanced_settings.pdf_render_dpi > 600.0
        {
            anyhow::bail!("PDF渲染DPI必须在72-600之间");
        }

        // 验证并发任务数
        if self.advanced_settings.max_concurrent_jobs < 1
            || self.advanced_settings.max_concurrent_jobs > 16
        {
            anyhow::bail!("最大并发任务数必须在1-16之间");
        }

        Ok(())
    }
}

impl OutputFormat {
    /// 获取文件扩展名
    pub fn extension(&self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "jpg",
            OutputFormat::Png => "png",
        }
    }

    /// 获取显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "JPEG",
            OutputFormat::Png => "PNG",
        }
    }

    /// 获取所有可用格式
    pub fn all_formats() -> Vec<(Self, &'static str)> {
        vec![(OutputFormat::Jpeg, "JPEG"), (OutputFormat::Png, "PNG")]
    }
}

impl ProcessingMode {
    /// 获取显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            ProcessingMode::SingleFile => "单个文件",
            ProcessingMode::Folder => "文件夹",
        }
    }

    /// 获取所有可用模式
    pub fn all_modes() -> Vec<(Self, &'static str)> {
        vec![
            (ProcessingMode::SingleFile, "单个文件"),
            (ProcessingMode::Folder, "文件夹"),
        ]
    }
}