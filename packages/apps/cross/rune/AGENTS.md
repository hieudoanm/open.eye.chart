# packages/apps/cross/rune — Rune shell agent rules

Native Rust/Rune desktop shell for the eye charts. The shell owns interaction
and rendering; the charts themselves are owned by `eye-core`.

## Commands

```sh
cargo run -p @open.eye.chart/workspace            # launch the app
cargo build -p @open.eye.chart/workspace
cargo clippy -p @open.eye.chart/workspace --all-targets -- -D warnings
cargo fmt --check
```

## Conventions

- **Purity boundary**: chart generation, letter selection, direction
  randomisation and all scoring math belong in `eye-core` — never reimplement
  them in the shell. The shell owns: input handling, the interactive state
  machine (current line, reveal, per-line scores), theme, rendering.
- Rune/rune-kit are git-pinned revs; never replace the UI with egui/eframe or
  a webview.
- State transitions are deterministic: `State::with_seed` must reproduce the
  exact same chart sequence, so e2e captures stay diffable. No wall-clock
  randomness outside `State::new`.
- Keyboard-first UI: every interactive control needs a key binding documented
  in `README.md`; keep the table in sync when adding one.
- `RUNE_THEME` env override exists for e2e — don't regress it.
- No medical or diagnostic claims anywhere in UI copy: this is a self-testing
  aid, not a diagnostic device.

## Validation

`cargo clippy -p @open.eye.chart/workspace --all-targets -- -D warnings` +
`cargo fmt --check` green; headless captures render both themes.
