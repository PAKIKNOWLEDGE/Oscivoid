use figlet_rs::{FIGlet, FIGure};
use std::path::PathBuf;

pub struct FigletRenderer {
    fonts: Vec<FIGlet>,
    pub font_names: Vec<String>,
    pub current: usize,
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

impl FigletRenderer {
    pub fn new() -> Self {
        let mut fonts = Vec::new();
        let mut font_names = Vec::new();
        let root = project_root();

        let font_files = [
            ("ANSI Shadow.flf", "ANSI Shadow"),
            ("Terrace.flf", "Terrace"),
        ];

        for (file, name) in &font_files {
            let path = root.join(file);
            eprintln!("Trying to load: {:?}", path);
            if path.exists() {
                match FIGlet::from_file(path.to_str().unwrap()) {
                    Ok(font) => {
                        fonts.push(font);
                        font_names.push(name.to_string());
                        eprintln!("Loaded font: {}", name);
                    }
                    Err(e) => eprintln!("Failed to load {}: {}", name, e),
                }
            } else {
                eprintln!("Font file not found: {:?}", path);
            }
        }

        if fonts.is_empty() {
            panic!("No FIGlet fonts found! Download .flf files to project root.");
        }

        FigletRenderer {
            fonts,
            font_names,
            current: 0,
        }
    }

    pub fn next_font(&mut self) {
        self.current = (self.current + 1) % self.fonts.len();
    }

    pub fn prev_font(&mut self) {
        if self.current == 0 {
            self.current = self.fonts.len() - 1;
        } else {
            self.current -= 1;
        }
    }

    pub fn current_font_name(&self) -> &str {
        &self.font_names[self.current]
    }

    pub fn render_time(&self, time_str: &str) -> FIGure<'_> {
        self.fonts[self.current]
            .convert(time_str)
            .expect("Failed to render text")
    }

    pub fn render_lines(&self, time_str: &str) -> Vec<String> {
        let figure = self.render_time(time_str);
        figure.to_string().lines().map(|s| s.to_string()).collect()
    }
}
