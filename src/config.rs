use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub display: DisplayConfig,
    pub colors: ColorsConfig,
    pub decorations: DecorationsConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DisplayConfig {
    pub tick_rate_ms: u64,
    pub show_seconds: bool,
    pub font_index: usize,
    pub theme_index: usize,
    /// true=不渲染背景（配合终端透明使用）
    pub transparent: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ColorsConfig {
    pub bg_r: u8,
    pub bg_g: u8,
    pub bg_b: u8,
    pub clock_r: u8,
    pub clock_g: u8,
    pub clock_b: u8,
    pub date_r: u8,
    pub date_g: u8,
    pub date_b: u8,
    pub progress_fg_r: u8,
    pub progress_fg_g: u8,
    pub progress_fg_b: u8,
    pub deco_r: u8,
    pub deco_g: u8,
    pub deco_b: u8,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DecorationsConfig {
    pub enabled: bool,
    pub chars: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            display: DisplayConfig {
                tick_rate_ms: 200,
                show_seconds: true,
                font_index: 0,
                theme_index: 0,
                transparent: false,
            },
            colors: ColorsConfig {
                bg_r: 42,
                bg_g: 26,
                bg_b: 58,
                clock_r: 255,
                clock_g: 182,
                clock_b: 193,
                date_r: 221,
                date_g: 160,
                date_b: 221,
                progress_fg_r: 255,
                progress_fg_g: 105,
                progress_fg_b: 180,
                deco_r: 255,
                deco_g: 105,
                deco_b: 180,
            },
            decorations: DecorationsConfig {
                enabled: true,
                chars: vec![
                    "✿".to_string(),
                    "❀".to_string(),
                    "✾".to_string(),
                    "✽".to_string(),
                    "🌸".to_string(),
                    "💮".to_string(),
                ],
            },
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let config_path = root.join("config.toml");

        if config_path.exists() {
            match fs::read_to_string(&config_path) {
                Ok(content) => match toml::from_str::<Config>(&content) {
                    Ok(config) => {
                        eprintln!("Loaded config from {:?}", config_path);
                        config
                    }
                    Err(e) => {
                        eprintln!("Failed to parse config: {}. Using defaults.", e);
                        Config::default()
                    }
                },
                Err(e) => {
                    eprintln!("Failed to read config: {}. Using defaults.", e);
                    Config::default()
                }
            }
        } else {
            eprintln!("No config.toml found, using defaults.");
            Config::default()
        }
    }
}
