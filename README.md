# MiniTop

A lightweight, multithreaded terminal system monitor written in Rust using Ratatui.

## Architecture

- Generic, thread-safe event loop.
- Event scheduling, cancellation and rescheduling.
- Separate scheduled and ready event queues.
- Dedicated timer and input worker threads.
- Condition-variable-based synchronization without busy waiting.
- RAII-based worker lifecycle management.
- Event-driven rendering and terminal resize handling.
- Separation of application state, event processing and rendering.

## Features

- Real-time memory and per-core CPU monitoring.
- Configurable refresh interval.
- Pause and resume.
- Responsive terminal UI.

## Running

```sh
cargo run --release
```

Built as an educational project to explore Rust, concurrency, event-driven architecture and terminal rendering.
