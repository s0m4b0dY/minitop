use std::{
    io::{self, Write},
    time::Duration,
};

use ratatui::{
    layout::{Constraint, Layout, Rect},
    macros::ratatui_core,
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Gauge, Paragraph},
};
use sysinfo::{Cpu, System};

use crate::{app::AppState, control::*, tprintln};

// ─────────────────────────────────────
// Configuration
// ─────────────────────────────────────

const TO_GIB: f64 = 1.0 / 1024.0 / 1024.0 / 1024.0;
const PROGRESS_BAR_WIDTH: usize = 20;
pub const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

// ─────────────────────────────────────
// Widgets
// ─────────────────────────────────────

// Value is a percentage in the range [0, 100].
fn progress_bar(value: f32, width: usize) -> String {
    let value = value.clamp(0.0, 100.0);
    let filled = (value / 100.0 * width as f32).round() as usize;

    let color = match value {
        ..=20.0 => WHITE,
        ..=50.0 => GREEN,
        ..=70.0 => YELLOW,
        _ => RED,
    };

    return format!(
        "{}{}{}{}",
        color,
        "█".repeat(filled),
        RESET,
        "░".repeat(width - filled)
    );
}

fn print_title(title: &str) {
    tprintln!("{}{}{}", BLUE, title, RESET);
    tprintln!("{}", "-".repeat(title.len()));
}

fn print_usage(label: &str, percentage: f32) {
    tprintln!(
        "{:>9} {} {:>6.2} %",
        label,
        progress_bar(percentage, PROGRESS_BAR_WIDTH),
        percentage
    );
}

// ─────────────────────────────────────
// Statistics rendering
// ─────────────────────────────────────

fn render_memory(frame: &mut ratatui::Frame, memory_area: Rect, stats: &System) {
    let total = stats.total_memory() as f64;
    let used = stats.used_memory() as f64;
    let available = stats.available_memory() as f64;

    let memory_block = Block::bordered()
        .style(Style::new().white())
        .border_type(ratatui::widgets::BorderType::Rounded);

    let inner_area = memory_block.inner(memory_area);

    let [text_area, gauge_area_with_text] =
        Layout::vertical([Constraint::Length(6), Constraint::Max(8)]).areas(inner_area.clone());

    let mut lines = Vec::new();
    lines.push(Line::from("Memory").style(Style::new().light_cyan()));
    lines.push(Line::from(format!(
        "{:15} {:5.2} GiB",
        "Total RAM:",
        total * TO_GIB
    )));
    lines.push(Line::from(format!(
        "{:15} {:5.2} GiB",
        "Used RAM:",
        used * TO_GIB
    )));
    lines.push(Line::from(format!(
        "{:15} {:5.2} GiB",
        "Available RAM:",
        available * TO_GIB
    )));
    lines.push(Line::from(format!(
        "{:15} {:5.2} %",
        "Memory usage:",
        used / total * 100.0
    )));

    let header = Paragraph::new(lines);

    frame.render_widget(memory_block, memory_area);
    frame.render_widget(header, text_area);

    let [gauge_area, _, gauge_text_area] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(gauge_area_with_text);
    let ratio = used / total;
    let color = if ratio < 70.0 {
        Color::LightCyan
    } else if ratio < 90.0 {
        Color::Yellow
    } else {
        Color::Red
    };
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color).bg(Color::DarkGray))
        .label("")
        .ratio(used / total);
    frame.render_widget(gauge, gauge_area);

    let gauge_text = Paragraph::new(format!("{:.2} %", used / total * 100.0))
        .alignment(ratatui::layout::HorizontalAlignment::Center);
    frame.render_widget(gauge_text, gauge_text_area);
}

fn render_header(frame: &mut ratatui::Frame, header_area: Rect, app: &AppState) {
    let [left_area, right_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(header_area);

    let title = Paragraph::new("MINITOP v0.2").style(Style::new().light_cyan());
    frame.render_widget(title, left_area);

    let (status_text, status_style) = if app.paused() {
        ("● Paused", Style::new().light_yellow())
    } else {
        ("● Running", Style::new().light_green())
    };

    let status = Paragraph::new(status_text)
        .style(status_style)
        .alignment(ratatui::layout::HorizontalAlignment::Right);
    frame.render_widget(status, right_area);
}

fn render_footer(frame: &mut ratatui::Frame, footer_area: Rect, app: &AppState) {
    let [splitter_area, shortcuts_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(footer_area);

    frame.render_widget(
        Block::new()
            .borders(Borders::TOP)
            .border_style(Style::new().fg(Color::DarkGray)),
        splitter_area,
    );

    let text = format!(
        "[Q] Quit | [P] {} | ↑ Increase rate | ↓ Decrease rate | Refresh rate: {} ms",
        if app.paused() { "Continue" } else { "Pause" },
        app.refresh_interval().as_millis()
    );
    
    frame.render_widget(
        Paragraph::new(text),
        shortcuts_area,
    );

    // let title = Paragraph::new("MINITOP v0.2").style(Style::new().light_cyan());
    // frame.render_widget(title, left_area);

    // let (status_text, status_style) = if app.paused() {
    //     ("● Paused", Style::new().light_yellow())
    // } else {
    //     ("● Running", Style::new().light_green())
    // };

    // let status = Paragraph::new(status_text)
    //     .style(status_style)
    //     .alignment(ratatui::layout::HorizontalAlignment::Right);
    // frame.render_widget(status, right_area);
}

fn make_gauge(ratio: f64) -> Gauge<'static> {
    let color = match ratio {
        ..0.5 => Color::LightGreen,
        ..0.7 => Color::Yellow,
        _ => Color::Red,
    };

    Gauge::default()
        .ratio(ratio)
        .label("")
        .gauge_style(Style::new().fg(color).bg(Color::DarkGray))
}

fn render_single_cpu(
    frame: &mut ratatui::Frame,
    cpu_label: &str,
    ratio: f32,
    cpu_area: &Rect,
    percentage_label: Option<&str>,
) {
    let [left_label_area, gauge_area, _, right_label_area] = Layout::horizontal([
        Constraint::Length(4),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(5),
    ])
    .areas(*cpu_area);

    let text: String = format!("{:.0}%", ratio * 100.0);
    frame.render_widget(Paragraph::new(cpu_label), left_label_area);
    frame.render_widget(make_gauge(ratio.into()), gauge_area);
    frame.render_widget(
        Paragraph::new(percentage_label.unwrap_or(&text)),
        right_label_area,
    );
}

fn render_cpu(frame: &mut ratatui::Frame, cpu_area: Rect, stats: &System) {
    let cpu_block = Block::bordered()
        .style(Style::new().white())
        .border_type(ratatui::widgets::BorderType::Rounded);

    let inner_area = cpu_block.inner(cpu_area);

    frame.render_widget(cpu_block, cpu_area);

    let [header_area, total_cpu_area, cpus_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(stats.cpus().len() as u16),
    ])
    .areas(inner_area.clone());

    frame.render_widget(
        Line::from("CPU usage").style(Style::new().light_cyan()),
        header_area,
    );

    let areas = Layout::vertical(std::iter::repeat_n(
        Constraint::Length(1),
        stats.cpus().len(),
    ))
    .split(cpus_area);

    render_single_cpu(
        frame,
        "All",
        stats.global_cpu_usage() / 100.0,
        &total_cpu_area,
        None,
    );

    for (i, (area, cpu)) in areas.iter().zip(stats.cpus().iter()).enumerate() {
        let label = format!("C{}", i);
        render_single_cpu(frame, &label, cpu.cpu_usage() / 100.0, &area, None);
    }
}

fn render_hints(app: &AppState) {
    tprintln!("{}", "-".repeat(20));
    tprintln!(
        "[Q] Quit | [P] {} | ↑ Increase rate | ↓ Decrease rate | Refresh rate: {} ms",
        if app.paused() { "Continue" } else { "Pause" },
        app.refresh_interval().as_millis()
    );
}

struct Areas {
    header: Rect,
    body: Rect,
    footer: Rect,
}

fn split_main_layout(area: Rect) -> Areas {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(area.inner(ratatui::layout::Margin {
        horizontal: 2,
        vertical: 2,
    }));

    Areas {
        header,
        body,
        footer,
    }
}

fn draw(frame: &mut ratatui::Frame, stats: &System, app: &AppState) {
    let areas = split_main_layout(frame.area());

    let [memory, cpu] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(areas.body);

    render_header(frame, areas.header, app);
    render_memory(frame, memory, stats);
    render_cpu(frame, cpu, stats);
    render_footer(frame, areas.footer, app);
}

pub fn render(
    terminal: &mut ratatui::prelude::Terminal<ratatui::prelude::CrosstermBackend<io::Stdout>>,
    stats: &System,
    app: &AppState,
) -> io::Result<()> {
    terminal.draw(|frame: &mut ratatui::Frame<'_>| draw(&mut *frame, stats, app))?;

    Ok(())
    // move_to_top_left_corner();

    // print_title("MINITOP");

    // render_memory(stats);
    // tprintln!();
    // render_cpu(stats);

    // render_hints(app);

    // io::stdout().flush()
}
