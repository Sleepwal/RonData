# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust project named `con_data` using Rust Edition 2024.

## Build Commands

- **Build**: `cargo build`
- **Build (release)**: `cargo build --release`
- **Run**: `cargo run`
- **Check**: `cargo check` (faster than build for verifying compilation)

## Testing

- **Run all tests**: `cargo test`
- **Run a specific test**: `cargo test <test_name>`
- **Run tests with output**: `cargo test -- --nocapture`

## Linting and Formatting

- **Format code**: `cargo fmt`
- **Check formatting**: `cargo fmt -- --check`
- **Run Clippy**: `cargo clippy`
- **Run Clippy (all targets)**: `cargo clippy --all-targets --all-features`

## Project Structure

```
.
├── Cargo.toml    # Package manifest
└── src/
    └── main.rs   # Entry point
```

## Rust Toolchain

- Rust version: 1.92.0
- Edition: 2024
