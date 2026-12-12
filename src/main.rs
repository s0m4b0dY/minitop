use std::{io::Write, println, thread::sleep, time::Duration};

use sysinfo::{Cpu, System};

fn print_title() {
    println!("System statistics");
    println!("{}", "-".repeat("System statistics".len()));
}

const TO_GB: f64 = 1.0 / 1024.0 / 1024.0 / 1024.0;
const CLEAR_EVERYTHING_AFTER_CURSOR: &str = "\x1b[K";

fn clear_the_screen() {
    print!("\x1b[2J");
}

fn move_to_top_left_corner() {
    print!("\x1b[H");
}

macro_rules! tprintln {
    ($($arg:tt)*) => {
        println!(
            "{}{}",
            format_args!($($arg)*),
            CLEAR_EVERYTHING_AFTER_CURSOR
        )
    };
}

const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const WHITE: &str = "\x1b[37m";

// value: percentage unit(0..100), not (0..1)
fn progress_bar(value: f32, width: usize) -> String {
    let bars_count: usize = (value / 100_f32 * width as f32).round() as usize;
    let color = match value {
        ..=20.0 => WHITE,
        ..=50.0 => GREEN,
        ..=70.0 => YELLOW,
        _ => RED
    };
    color.to_owned() + "█".repeat(bars_count).as_str() + RESET + "░".repeat(width - bars_count).as_str()
}

const PROGRESS_BAR_WIDTH: usize = 20;

fn main() -> std::io::Result<()> {
    let mut stats = System::new();
    println!("Starting...");

    sleep(Duration::from_secs(1));

    stats.refresh_all();
    clear_the_screen();
    loop {
        move_to_top_left_corner();
        print_title();

        tprintln!("Total RAM: {:.2} GiB", stats.total_memory() as f64 * TO_GB);
        tprintln!("Used RAM: {:.2} GiB", stats.used_memory() as f64 * TO_GB);
        tprintln!(
            "Available RAM: {:.2} GiB",
            stats.available_memory() as f64 * TO_GB
        );
        tprintln!(
            "Memory usage: {:.2} %",
            stats.used_memory() as f64 / stats.total_memory() as f64 * 100.0
        );

        println!();
        
        let percentage = stats.global_cpu_usage();
        tprintln!("{:>9} {:^20} {:>6.2} %", "Total CPU", progress_bar(percentage, PROGRESS_BAR_WIDTH), percentage);
        stats
            .cpus()
            .iter()
            .map(Cpu::cpu_usage)
            .enumerate()
            .for_each(|(i, usage)| tprintln!("{:>9} {:^20} {:>6.2} %", std::format!("CPU {}", i), progress_bar(usage, PROGRESS_BAR_WIDTH), usage));

        std::io::stdout().flush()?;

        sleep(Duration::from_secs(1));

        stats.refresh_all();

    }
}
