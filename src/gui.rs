use ratatui::{
    Frame,
    layout::{Constraint, HorizontalAlignment, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Gauge, Paragraph},
};
use sysinfo::System;

use crate::app::AppState;

const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

fn panel() -> Block<'static> {
    Block::bordered()
        .style(Style::new().white())
        .border_type(BorderType::Rounded)
}

// Gauge::ratio expects a finite value in [0, 1], not a percentage.
fn normalize_ratio(ratio: f64) -> f64 {
    if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn make_gauge(ratio: f64, color: Color) -> Gauge<'static> {
    Gauge::default()
        .ratio(ratio)
        .label("")
        .gauge_style(Style::new().fg(color).bg(Color::DarkGray))
}

fn render_memory(frame: &mut Frame<'_>, area: Rect, stats: &System) {
    let total = stats.total_memory() as f64;
    let used = stats.used_memory() as f64;
    let available = stats.available_memory() as f64;
    let ratio = if total > 0.0 {
        normalize_ratio(used / total)
    } else {
        0.0
    };
    let usage = if total > 0.0 {
        format!("{:.2} %", ratio * 100.0)
    } else {
        String::from("N/A")
    };

    let block = panel();
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [text_area, gauge_area, _, gauge_text_area, _] = Layout::vertical([
        Constraint::Length(6),
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);

    let lines = vec![
        Line::from("Memory").light_cyan(),
        Line::from(format!(
            "{:15} {:5.2} GiB",
            "Total RAM:",
            total / BYTES_PER_GIB
        )),
        Line::from(format!(
            "{:15} {:5.2} GiB",
            "Used RAM:",
            used / BYTES_PER_GIB
        )),
        Line::from(format!(
            "{:15} {:5.2} GiB",
            "Available RAM:",
            available / BYTES_PER_GIB
        )),
        Line::from(format!("{:15} {usage}", "Memory usage:")),
    ];
    frame.render_widget(Paragraph::new(lines), text_area);

    let color = match ratio {
        ..0.7 => Color::LightCyan,
        ..0.9 => Color::Yellow,
        _ => Color::Red,
    };
    frame.render_widget(make_gauge(ratio, color), gauge_area);
    frame.render_widget(Paragraph::new(usage).centered(), gauge_text_area);
}

fn render_header(frame: &mut Frame<'_>, area: Rect, app: &AppState) {
    let [left, right] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(area);

    frame.render_widget(Paragraph::new("MINITOP v0.2").light_cyan(), left);

    let status = if app.paused() {
        Paragraph::new("● Paused").light_yellow()
    } else {
        Paragraph::new("● Running").light_green()
    };
    frame.render_widget(status.alignment(HorizontalAlignment::Right), right);
}

fn render_footer(frame: &mut Frame<'_>, area: Rect, app: &AppState) {
    let [splitter, shortcuts] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

    frame.render_widget(
        Block::new()
            .borders(Borders::TOP)
            .border_style(Style::new().fg(Color::DarkGray)),
        splitter,
    );

    let text = format!(
        "[Q] Quit | [P] {} | ↑ Longer | ↓ Shorter | Interval: {} ms",
        if app.paused() { "Continue" } else { "Pause" },
        app.refresh_interval().as_millis()
    );
    frame.render_widget(Paragraph::new(text), shortcuts);
}

fn render_single_cpu(frame: &mut Frame<'_>, area: Rect, label: &str, usage: f32) {
    let ratio = normalize_ratio(f64::from(usage) / 100.0);
    let color = match ratio {
        ..0.5 => Color::LightGreen,
        ..0.7 => Color::Yellow,
        _ => Color::Red,
    };
    let [left, gauge, _, right] = Layout::horizontal([
        Constraint::Length(4),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(5),
    ])
    .areas(area);

    frame.render_widget(Paragraph::new(label), left);
    frame.render_widget(make_gauge(ratio, color), gauge);
    frame.render_widget(Paragraph::new(format!("{:.0}%", ratio * 100.0)), right);
}

fn render_cpu(frame: &mut Frame<'_>, area: Rect, stats: &System) {
    let block = panel();
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [header, total, cores] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);

    frame.render_widget(Line::from("CPU usage").light_cyan(), header);
    render_single_cpu(frame, total, "All", stats.global_cpu_usage());

    // Only create one-cell rows that fit in the visible area. A large CPU count
    // or a small terminal must not squeeze several gauges onto the same row.
    for (i, cpu) in stats
        .cpus()
        .iter()
        .take(usize::from(cores.height))
        .enumerate()
    {
        let row = Rect::new(cores.x, cores.y + i as u16, cores.width, 1);
        let label = format!("C{i}");
        render_single_cpu(frame, row, &label, cpu.cpu_usage());
    }
}

pub(crate) fn render(frame: &mut Frame<'_>, app: &AppState) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(frame.area().inner(Margin {
        horizontal: 2,
        vertical: 2,
    }));
    let [memory, cpu] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(body);

    render_header(frame, header, app);
    render_memory(frame, memory, app.stats());
    render_cpu(frame, cpu, app.stats());
    render_footer(frame, footer, app);
}
