use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    let c = &app.config.colors;

    if !app.config.display.transparent {
        let bg = Color::Rgb(c.bg_r, c.bg_g, c.bg_b);
        let bg_block = Block::default().style(Style::default().bg(bg));
        f.render_widget(bg_block, area);
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(50),
            Constraint::Percentage(15),
            Constraint::Percentage(25),
        ])
        .split(area);

    draw_decorations(f, app, chunks[0]);
    draw_clock(f, app, chunks[1]);

    let date_color = Color::Rgb(c.date_r, c.date_g, c.date_b);
    let date_style = Style::default().fg(date_color);
    let date_para = Paragraph::new(app.clock.date_str.clone())
        .style(date_style)
        .alignment(Alignment::Center);
    f.render_widget(date_para, chunks[2]);

    draw_progress_bars(f, app, chunks[3]);
}

fn draw_decorations(f: &mut Frame, app: &App, area: Rect) {
    if !app.config.decorations.enabled {
        return;
    }

    let c = &app.config.colors;
    let width = area.width as usize;
    let mut deco_line = String::new();
    let chars = &app.config.decorations.chars;

    for i in 0..width {
        let idx = (i + app.deco_offset) % (chars.len() * 3);
        if idx % 3 == 0 {
            deco_line.push_str(&chars[(i / 7) % chars.len()]);
        } else {
            deco_line.push(' ');
        }
    }

    let style = Style::default().fg(Color::Rgb(c.deco_r, c.deco_g, c.deco_b));
    let para = Paragraph::new(deco_line).style(style).alignment(Alignment::Center);
    f.render_widget(para, area);
}

fn draw_clock(f: &mut Frame, app: &App, area: Rect) {
    let c = &app.config.colors;
    let clock = &app.clock;

    let time_str = format!("{:02}:{:02}:{:02}", clock.hour, clock.minute, clock.second);
    let ascii_art = app.font_renderer.render_lines(&time_str);
    let font_name = app.font_renderer.current_font_name();
    let art_text = format!("{}\n\n[{}]", ascii_art.join("\n"), font_name);

    let style = Style::default().fg(Color::Rgb(c.clock_r, c.clock_g, c.clock_b));
    let para = Paragraph::new(art_text).style(style).alignment(Alignment::Center);
    f.render_widget(para, area);
}

fn draw_progress_bars(f: &mut Frame, app: &App, area: Rect) {
    let c = &app.config.colors;

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .margin(2)
        .split(area);

    let fg = Color::Rgb(c.progress_fg_r, c.progress_fg_g, c.progress_fg_b);
    let bg = if app.config.display.transparent {
        Color::Reset
    } else {
        Color::Rgb(c.bg_r + 16, c.bg_g + 16, c.bg_b + 16)
    };

    let day_label = format!("Day  {}%", (app.clock.day_progress * 100.0) as u32);
    let day_gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE).title(day_label))
        .gauge_style(Style::default().fg(fg).bg(bg))
        .ratio(app.clock.day_progress);
    f.render_widget(day_gauge, chunks[0]);

    let year_label = format!("Year {}%", (app.clock.year_progress * 100.0) as u32);
    let year_gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE).title(year_label))
        .gauge_style(Style::default().fg(fg).bg(bg))
        .ratio(app.clock.year_progress);
    f.render_widget(year_gauge, chunks[1]);
}
