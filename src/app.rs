use crate::clock::ClockState;
use crate::config::{Config, THEMES};
use crate::font::FigletRenderer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayMode {
    Full,
    Clock,
    Compact,
}

pub struct App {
    pub clock: ClockState,
    pub deco_offset: usize,
    pub font_renderer: FigletRenderer,
    pub config: Config,
    pub current_theme: usize,
    pub display_mode: DisplayMode,
}

impl App {
    pub fn new() -> Self {
        let config = Config::load();
        let mut font_renderer = FigletRenderer::new();
        font_renderer.current = config.display.font_index;
        let current_theme = config.display.theme_index.min(THEMES.len() - 1);

        App {
            clock: ClockState::now(),
            deco_offset: 0,
            font_renderer,
            config,
            current_theme,
            display_mode: DisplayMode::Full,
        }
    }

    pub fn tick(&mut self) {
        self.clock = ClockState::now();
        self.deco_offset = self.deco_offset.wrapping_add(1);
    }

    pub fn next_font(&mut self) {
        self.font_renderer.next_font();
    }

    pub fn prev_font(&mut self) {
        self.font_renderer.prev_font();
    }

    pub fn cycle_theme(&mut self) {
        self.current_theme = (self.current_theme + 1) % THEMES.len();
    }

    pub fn cycle_mode(&mut self) {
        self.display_mode = match self.display_mode {
            DisplayMode::Full => DisplayMode::Clock,
            DisplayMode::Clock => DisplayMode::Compact,
            DisplayMode::Compact => DisplayMode::Full,
        };
    }
}
