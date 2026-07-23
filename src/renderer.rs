use ratatui::{
    prelude::*,
    widgets::{Block, LineGauge, Paragraph},
};

use crate::app::{App, DisplayMode};
use crate::config::THEMES;

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    let theme = THEMES[app.current_theme];

    if !app.config.display.transparent {
        let bg = Color::Rgb(theme.bg.0, theme.bg.1, theme.bg.2);
        f.render_widget(Block::default().style(Style::default().bg(bg)), area);
    }

    match app.display_mode {
        DisplayMode::Full => draw_full(f, app, area),
        DisplayMode::Clock => draw_clock_only(f, app, area),
        DisplayMode::Compact => draw_compact(f, app, area),
    }
}

fn draw_full(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(area);

    draw_decorations(f, app, chunks[0]);
    draw_date(f, app, chunks[1]);
    draw_clock(f, app, chunks[3]);
    draw_progress(f, app, chunks[5]);
}

fn draw_clock_only(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(10),
        Constraint::Fill(1),
    ])
    .split(area);

    draw_clock(f, app, chunks[1]);
}

fn draw_compact(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(area);

    draw_date(f, app, chunks[0]);
    draw_clock(f, app, chunks[2]);
    draw_progress(f, app, chunks[4]);
}

fn draw_decorations(f: &mut Frame, app: &App, area: Rect) {
    if !app.config.decorations.enabled {
        return;
    }

    let theme = THEMES[app.current_theme];
    let deco_chars = ['━', '┅', '╌', '░', '▒', '▓'];

    let line: String = (0..area.width)
        .map(|i| {
            let idx = (i as usize + app.deco_offset) % deco_chars.len();
            deco_chars[idx]
        })
        .collect();

    let style = Style::default().fg(Color::Rgb(theme.deco.0, theme.deco.1, theme.deco.2));
    let para = Paragraph::new(line).style(style).alignment(Alignment::Center);
    f.render_widget(para, area);
}

fn draw_date(f: &mut Frame, app: &App, area: Rect) {
    let theme = THEMES[app.current_theme];
    let style = Style::default().fg(Color::Rgb(theme.date.0, theme.date.1, theme.date.2));
    let para = Paragraph::new(app.clock.date_str.clone())
        .style(style)
        .alignment(Alignment::Center);
    f.render_widget(para, area);
}

fn draw_clock(f: &mut Frame, app: &App, area: Rect) {
    let theme = THEMES[app.current_theme];
    let sep = if app.clock.colon_visible { ":" } else { " " };
    let time_str = format!("{:02}{}{:02}{}{:02}", app.clock.hour, sep, app.clock.minute, sep, app.clock.second);
    let ascii_art = app.font_renderer.render_lines(&time_str);
    let font_name = app.font_renderer.current_font_name();
    let art_text = format!("{}\n\n[{}]", ascii_art.join("\n"), font_name);

    let style = Style::default().fg(Color::Rgb(theme.clock.0, theme.clock.1, theme.clock.2));
    let para = Paragraph::new(art_text).style(style).alignment(Alignment::Center);
    f.render_widget(para, area);
}

fn draw_progress(f: &mut Frame, app: &App, area: Rect) {
    let theme = THEMES[app.current_theme];

    let area = Rect {
        x: area.x + 2,
        y: area.y,
        width: area.width.saturating_sub(4),
        height: area.height,
    };
    let chunks = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let fg = Color::Rgb(theme.progress.0, theme.progress.1, theme.progress.2);
    let bg = if app.config.display.transparent {
        Color::Reset
    } else {
        Color::Rgb(
            theme.bg.0.saturating_add(16),
            theme.bg.1.saturating_add(16),
            theme.bg.2.saturating_add(16),
        )
    };

    let gauge_style = Style::default().fg(fg);

    let day_label = format!("Day {:.1}%", app.clock.day_progress * 100.0);
    let day_gauge = LineGauge::default()
        .label(day_label)
        .filled_style(gauge_style)
        .unfilled_style(Style::default().bg(bg))
        .ratio(app.clock.day_progress);
    f.render_widget(day_gauge, chunks[0]);

    let year_label = format!("Year {:.1}%", app.clock.year_progress * 100.0);
    let year_gauge = LineGauge::default()
        .label(year_label)
        .filled_style(gauge_style)
        .unfilled_style(Style::default().bg(bg))
        .ratio(app.clock.year_progress);
    f.render_widget(year_gauge, chunks[1]);
}
