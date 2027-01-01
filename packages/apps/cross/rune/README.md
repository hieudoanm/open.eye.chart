# @open.eye.chart/workspace (Rune shell)

The native desktop app: a quiet, keyboard-driven window that renders
interactive visual-acuity charts for self-testing at home. Built with Rune +
rune-kit (git-pinned), with all chart generation and scoring provided by the
pure [`eye-core`](../../../../crates/eye-core) crate.

Three chart kinds, one keystroke apart:

- **Snellen** — the classic letter chart, one randomised line at a time
- **logMAR** — research-grade letter chart with per-letter scoring
- **Tumbling E** — direction-only optotypes; answer with the arrow keys

## Run

```sh
cargo run -p @open.eye.chart/workspace
```

## Controls

| Key | Action |
| --- | --- |
| `1` / `2` / `3` | Switch chart: Snellen / logMAR / Tumbling E |
| `←` `↑` or `p` / `k` | Previous line |
| `→` `↓` or `n` / `j` | Next line |
| `space` / `enter` / `r` | Reveal or hide the current line's letters |
| `g` | Regenerate the chart (new random seed) |
| `0` | Reset all scores |
| arrow keys | Answer the Tumbling E direction (single-E lines) |

## Structure

- `src/main.rs` — entry point, `AppSpec`, global key bindings
- `src/state.rs` — interactive state machine: current line, reveal flag,
  per-line scores, deterministic seeding (`State::with_seed` for e2e)
- `src/view.rs` — rendering: header, chart switcher, per-kind chart bodies,
  serif optotypes
- `src/theme.rs` — the `eye_kit` theme (accent `#38bdf8`, dark/light palettes)
- `e2e/` — headless captures in `e2e/screenshots` (not committed)

`RUNE_THEME=light|dark|system` overrides the OS appearance for reproducible
captures.
