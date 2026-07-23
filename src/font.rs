use figlet_rs::{FIGlet, FIGure};
use std::path::Path;

pub struct FigletRenderer {
    fonts: Vec<FIGlet>,
    pub font_names: Vec<String>,
    pub current: usize,
}

impl FigletRenderer {
    pub fn new() -> Self {
        let mut fonts = Vec::new();
        let mut font_names = Vec::new();

        // 内嵌字体（编译进二进制，无需外部文件）
        let embedded_fonts: [(&str, &str); 2] = [
            (include_str!("../ANSI Shadow.flf"), "ANSI Shadow"),
            (include_str!("../Terrace.flf"), "Terrace"),
        ];

        for (data, name) in &embedded_fonts {
            match FIGlet::from_content(data) {
                Ok(font) => {
                    fonts.push(font);
                    font_names.push(name.to_string());
                }
                Err(e) => eprintln!("Failed to load embedded font {}: {}", name, e),
            }
        }

        // 尝试加载外部字体文件（覆盖/补充内嵌字体）
        let font_files: [(&str, &str); 2] = [
            ("ANSI Shadow.flf", "ANSI Shadow"),
            ("Terrace.flf", "Terrace"),
        ];

        for (file, name) in &font_files {
            let path = Path::new(file);
            if path.exists() && !font_names.contains(&name.to_string()) {
                match FIGlet::from_file(path.to_str().unwrap()) {
                    Ok(font) => {
                        fonts.push(font);
                        font_names.push(name.to_string());
                    }
                    Err(e) => eprintln!("Failed to load {}: {}", name, e),
                }
            }
        }

        if fonts.is_empty() {
            panic!("No FIGlet fonts found!");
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
