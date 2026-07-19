use crate::clock::ClockState;
use crate::config::Config;
use crate::font::FigletRenderer;

pub struct App {
    pub clock: ClockState,
    pub deco_offset: usize,
    pub font_renderer: FigletRenderer,
    pub config: Config,
}

impl App {
    pub fn new() -> Self {
        let config = Config::load();
        let mut font_renderer = FigletRenderer::new();
        font_renderer.current = config.display.font_index;

        App {
            clock: ClockState::now(),
            deco_offset: 0,
            font_renderer,
            config,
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
}
