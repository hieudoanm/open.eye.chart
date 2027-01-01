# Open Eye Chart

A native Rust + Rune desktop app for visual-acuity screening with three classic
optotype charts:

- **Snellen** — the familiar letter chart from 20/200 to 20/10
- **LogMAR** — five letters per line, logarithmic size steps, per-letter scoring
- **Tumbling E** — direction-based optotypes for non-readers and children

The implementation is ported from the ophthalmology vision games in
`companion.duolingo.com` and rebuilt as a standalone native app.

## Run

```sh
cargo run -p @open.eye.chart/workspace
```

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `1` / `2` / `3` | Snellen / LogMAR / Tumbling E |
| `n` / `p` | next / previous line |
| arrow keys | navigate lines, or answer a single Tumbling E |
| `r`, `space`, `enter` | reveal / hide answer |
| `g` | generate a fresh randomized chart |
| `0` | reset scores |

## Develop

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```
