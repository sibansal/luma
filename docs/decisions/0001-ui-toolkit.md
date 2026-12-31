# 0001: Build the UI with egui (eframe)

Date: 2026-12-31. Status: accepted, open to revisit before milestone 3.

## Context

The app must be written in Rust, draw a custom taskbar and switch between quite different themes. The development machine has the Command Line Tools, not full Xcode.

## Options

| Option | For | Against |
|---|---|---|
| egui / eframe | Pure Rust, small API, everything themeable, quick to build | Does not look or behave natively; weaker accessibility and text input than AppKit |
| iced | Pure Rust, structured state model | More code per screen; custom widgets cost more |
| GPUI | Fast, designed for macOS | API still changing; heavier setup |
| Slint | Declarative, mature tooling | Separate markup language; license terms to review |
| AppKit through objc2 | Fully native | Much more `unsafe` code; custom themes fight the toolkit |

## Decision

Use egui. luma draws its own look anyway, so native widgets matter little, and speed of iteration matters most now.

## Consequences

- `luma-core` and `luma-platform` have no egui dependency, so changing toolkit means rewriting only the `luma` crate.
- Drag and drop with other apps and shell-level window types will need AppKit calls in `luma-platform`. Prototype these early in M3; if they do not work with eframe's window, revisit this decision.
