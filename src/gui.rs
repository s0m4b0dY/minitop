use std::{
    io::{self, Write},
    time::Duration,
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

    format!(
        "{}{}{}{}",
        color,
        "█".repeat(filled),
        RESET,
        "░".repeat(width - filled)
    )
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

fn render_memory(stats: &System) {
    let total = stats.total_memory() as f64;
    let used = stats.used_memory() as f64;
    let available = stats.available_memory() as f64;

    tprintln!("Total RAM: {:.2} GiB", total * TO_GIB);
    tprintln!("Used RAM: {:.2} GiB", used * TO_GIB);
    tprintln!("Available RAM: {:.2} GiB", available * TO_GIB);
    tprintln!("Memory usage: {:.2} %", used / total * 100.0);
}

fn render_cpu(stats: &System) {
    print_usage("Total CPU", stats.global_cpu_usage());

    stats
        .cpus()
        .iter()
        .map(Cpu::cpu_usage)
        .enumerate()
        .for_each(|(i, usage)| {
            print_usage(&format!("CPU {}", i), usage);
        });
}

fn render_hints(app: &AppState) {
    tprintln!("{}", "-".repeat(20));
    tprintln!(
        "[Q] Quit | [P] {} | ↑ Increase rate | ↓ Decrease rate | Refresh rate: {} ms",
        if app.paused() { "Continue" } else { "Pause" },
        app.refresh_interval().as_millis()
    );
}

pub fn render(stats: &System, app: &AppState) -> io::Result<()> {
    move_to_top_left_corner();

    print_title("MINITOP");

    render_memory(stats);
    tprintln!();
    render_cpu(stats);

    render_hints(app);

    io::stdout().flush()
}
