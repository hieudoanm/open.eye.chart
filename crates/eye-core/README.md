# eye-core

Pure visual-acuity chart generation and scoring — the substance of Open Eye
Chart. Chart-generation logic ported from the vision games in
`companion.duolingo.com`, reimplemented as a dependency-free Rust library.

## What it provides

| API | Purpose |
| --- | --- |
| `ChartKind` | Snellen / logMAR / Tumbling E — with titles and the `ALL` table |
| `Direction` | Up / Down / Left / Right, for Tumbling E answers |
| `XorShift` | Deterministic seeded RNG: `next_u64`, `below`, `shuffle` |
| `LineSpec` + `SNELLEN_SPECS` / `TUMBLING_E_SPECS` / `LOGMAR_SPECS` | The optometric line tables — size, letter count, labels |
| `SNELLEN_LETTERS` / `LOGMAR_LETTERS` | The standard legibility-balanced optotype letter sets |
| `generate_snellen` / `generate_logmar` / `generate_tumbling_e` | Full randomised charts from an `XorShift` |
| `logmar_total` | Letter-scored logMAR total across per-line correct counts |
| `tumbling_correct_count` | Correct-answer tally for Tumbling E |
| `spaced_letters` | Display helper for letter spacing |

## Design rules

- **Deterministic**: everything random flows through the caller-supplied
  `XorShift` seed — same seed, same chart, every time. The crate never seeds
  itself from the wall clock.
- **Pure**: no filesystem, clock, threads, or UI imports. Models in, models
  out.
- **Scoring is honest logMAR letter-scoring**: each correct letter earns
  0.02 logMAR, so a perfect 5-letter line improves the score by 0.1 —
  implemented in `logmar_total` and unit-tested.
