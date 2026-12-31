# crates/eye-core — pure eye-chart math

Visual-angle optotype sizing, Snellen/ETDRS chart models. No filesystem,
clock, or UI imports — the purity boundary is the testing strategy.

## Conventions

- Physical accuracy is the product's promise: every sizing function is pure
  and unit-tested against known optometric values (a 6/6 letter is 8.73 mm
  tall at 6 m — never approximate what optometry specifies exactly).
- Screen calibration (dpi/scale measurement) belongs to the app shell; this
  crate only converts once numbers are known.
