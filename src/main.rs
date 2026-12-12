
use std::{
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

use sysinfo::{Cpu, System};

// ─────────────────────────────────────
// Configuration
// ─────────────────────────────────────

const TO_GIB: f64 = 1.0 / 1024.0 / 1024.0 / 1024.0;
const PROGRESS_BAR_WIDTH: usize = 20;
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

// ─────────────────────────────────────
// Terminal escape sequences
// ─────────────────────────────────────

const CLEAR_SCREEN: &str = "\x1b[2J";
const CLEAR_EVERYTHING_AFTER_CURSOR: &str = "\x1b[K";
const TOP_LEFT_CORNER: &str = "\x1b[H";

const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const WHITE: &str = "\x1b[37m";

// ─────────────────────────────────────
// Terminal primitives
// ─────────────────────────────────────

macro_rules! tprintln {
    () => {
        println!("{}", CLEAR_EVERYTHING_AFTER_CURSOR)
    };
    ($($arg:tt)*) => {
        println!(
            "{}{}",
            format_args!($($arg)*),
            CLEAR_EVERYTHING_AFTER_CURSOR
        )
    };
}

fn clear_screen() {
    print!("{}", CLEAR_SCREEN);
}

fn move_to_top_left_corner() {
    print!("{}", TOP_LEFT_CORNER);
}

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
    ); // NOTE: without a return statement the static analyzer breaks down somehow
}

fn print_title(title: &str) {
    tprintln!("{}", title);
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

fn render(stats: &System) -> io::Result<()> {
    move_to_top_left_corner();

    print_title("System statistics");

    render_memory(stats);
    tprintln!();
    render_cpu(stats);

    io::stdout().flush()
}

// ─────────────────────────────────────
// Application
// ─────────────────────────────────────

fn main() -> io::Result<()> {
    let mut stats = System::new();

    println!("Starting...");

    stats.refresh_memory();
    stats.refresh_cpu_all();

    sleep(REFRESH_INTERVAL);

    clear_screen();

    loop {
        stats.refresh_memory();
        stats.refresh_cpu_all();

        render(&stats)?;

        sleep(REFRESH_INTERVAL);
    }
}
