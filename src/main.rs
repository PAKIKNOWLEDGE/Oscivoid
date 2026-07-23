mod app;
mod clock;
mod config;
mod font;
mod renderer;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen, SetTitle},
};
use ratatui::prelude::*;
use std::io;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = app::App::new();
    let tick_rate = Duration::from_millis(app.config.display.tick_rate_ms);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| renderer::draw(f, &app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Left => app.prev_font(),
                        KeyCode::Right => app.next_font(),
                        KeyCode::Tab => app.cycle_mode(),
                        KeyCode::Char('t') => app.cycle_theme(),
                        _ => {}
                    }
                }
            }
        }
        if last_tick.elapsed() >= tick_rate {
            app.tick();
            let title = format!(
                "{:02}:{:02}:{:02} · Oscivoid",
                app.clock.hour, app.clock.minute, app.clock.second
            );
            let _ = execute!(std::io::stdout(), SetTitle(&title));
            last_tick = Instant::now();
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
