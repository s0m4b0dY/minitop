use std::{println, thread::sleep, time::Duration};

use sysinfo::{Cpu, System};

fn print_title() {
    println!("System statistics");
    println!("{}", "-".repeat("System statistics".len()));
}

const TO_GB: f64 = 1.0 / 1024.0 / 1024.0 / 1024.0;

fn main() {
    let mut stats = System::new();

    stats.refresh_all();
    print_title();

    println!("Total RAM: {:.2} GiB", stats.total_memory() as f64 * TO_GB);
    println!("Used RAM: {:.2} GiB", stats.used_memory() as f64 * TO_GB);
    println!(
        "Available RAM: {:.2} GiB",
        stats.available_memory() as f64 * TO_GB
    );
    println!(
        "Memory usage: {:.2} %",
        stats.used_memory() as f64 / stats.total_memory() as f64 * 100.0
    );

    sleep(Duration::from_secs(1));

    println!("");

    stats.refresh_all();

    println!(
        "Total CPU: {} %",
        stats.cpus().iter().map(|c| c.cpu_usage()).sum::<f32>() / stats.cpus().len() as f32
    );
    stats
        .cpus()
        .iter()
        .map(Cpu::cpu_usage)
        .enumerate()
        .for_each(|(i, usage)| println!("CPU {}: {} %", i, usage));
}
