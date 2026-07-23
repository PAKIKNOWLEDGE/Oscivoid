use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub bg: (u8, u8, u8),
    pub clock: (u8, u8, u8),
    pub date: (u8, u8, u8),
    pub progress: (u8, u8, u8),
    pub deco: (u8, u8, u8),
}

pub const THEMES: &[Theme] = &[
    // 0: Catppuccin Latte
    Theme {
        name: "Catppuccin Latte",
        bg: (239, 241, 245),
        clock: (30, 102, 245),
        date: (108, 111, 133),
        progress: (234, 118, 203),
        deco: (204, 208, 218),
    },
    // 1: Catppuccin Frappuccino
    Theme {
        name: "Catppuccin Frappuccino",
        bg: (48, 52, 70),
        clock: (140, 170, 238),
        date: (165, 173, 206),
        progress: (244, 184, 228),
        deco: (65, 69, 89),
    },
    // 2: Catppuccin Macchiato
    Theme {
        name: "Catppuccin Macchiato",
        bg: (36, 39, 58),
        clock: (138, 173, 244),
        date: (165, 173, 203),
        progress: (245, 189, 230),
        deco: (54, 58, 79),
    },
    // 3: Catppuccin Mocha
    Theme {
        name: "Catppuccin Mocha",
        bg: (30, 30, 46),
        clock: (137, 180, 250),
        date: (166, 173, 200),
        progress: (245, 194, 231),
        deco: (49, 50, 68),
    },
    // 4: Tokyo Night
    Theme {
        name: "Tokyo Night",
        bg: (26, 27, 38),
        clock: (125, 207, 255),
        date: (169, 177, 214),
        progress: (187, 154, 247),
        deco: (59, 66, 97),
    },
    // 5: Tokyo Night Storm
    Theme {
        name: "Tokyo Night Storm",
        bg: (36, 40, 59),
        clock: (125, 207, 255),
        date: (169, 177, 214),
        progress: (187, 154, 247),
        deco: (41, 46, 66),
    },
    // 6: Tokyo Night Moon
    Theme {
        name: "Tokyo Night Moon",
        bg: (34, 36, 54),
        clock: (134, 225, 252),
        date: (130, 139, 184),
        progress: (192, 153, 255),
        deco: (47, 51, 77),
    },
    // 7: Tokyo Night Day
    Theme {
        name: "Tokyo Night Day",
        bg: (229, 228, 217),
        clock: (30, 59, 138),
        date: (107, 110, 133),
        progress: (122, 46, 160),
        deco: (205, 204, 212),
    },
    // 8: Rose Pine
    Theme {
        name: "Rose Pine",
        bg: (25, 23, 36),
        clock: (156, 207, 216),
        date: (144, 140, 170),
        progress: (235, 188, 186),
        deco: (38, 35, 58),
    },
    // 9: Dracula
    Theme {
        name: "Dracula",
        bg: (40, 42, 54),
        clock: (139, 233, 253),
        date: (98, 114, 164),
        progress: (255, 121, 198),
        deco: (68, 71, 90),
    },
    // 10: Nord
    Theme {
        name: "Nord",
        bg: (46, 52, 64),
        clock: (136, 192, 208),
        date: (76, 86, 106),
        progress: (191, 97, 106),
        deco: (59, 66, 82),
    },
    // 11: Gruvbox Dark
    Theme {
        name: "Gruvbox Dark",
        bg: (40, 40, 40),
        clock: (235, 219, 178),
        date: (146, 131, 116),
        progress: (184, 187, 38),
        deco: (60, 56, 54),
    },
];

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
        let config_path = PathBuf::from("config.toml");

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
