# AGENTS.md — open.eye.chart

Open Eye Chart: a native Rust + Rune desktop app for visual-acuity screening
with Snellen, LogMAR, and Tumbling E charts. The chart content and interaction
model were ported from the ophthalmology vision games in
`companion.duolingo.com`.

## Structure

- `crates/eye-core` — pure chart models, deterministic generation and scoring
- `packages/apps/cross/rune` — native Rune/rune-kit app
- `scripts` — local verification helpers

## Commands

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p @open.eye.chart/workspace
```

## Conventions

- Rust edition 2024; Rune/rune-kit are git-pinned.
- Chart generation and scoring belong in `eye-core`; the Rune crate owns only
  application state and rendering.
- Do not replace the UI with egui/eframe or a webview.
