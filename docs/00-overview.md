# Overview

Open Eye Chart is a native desktop vision-testing application: calibrated
letter optotypes rendered at exact physical sizes so a laptop or external
monitor can stand in for a wall-mounted Snellen chart.

## The problem

Printed eye charts assume a fixed testing distance and room lighting, and
projector charts are clinic equipment. Anyone curious about their own vision —
or monitoring it between eye exams, or checking a child's — has no convenient,
accurate home option. Screen-based tests exist as web pages that make no
serious attempt at physical calibration: a letter whose size in millimetres is
wrong is a measurement that means nothing.

## The product shape

- **Calibrated sizing is the core promise.** Optotypes are sized in
  millimetres from the Snellen/ETDRS specifications, converted to screen
  points through measured or user-confirmed display density. The sizing math
  is pure, unit-tested, and lives in `crates/eye-core`; the app shell owns
  only measurement and rendering.
- **Native rendering.** Rust + Rune, following the fleet's other desktop apps:
  crisp vector optotypes at any size, offline, no webview.
- **Honest scope.** A self-testing and monitoring tool, explicitly not a
  diagnostic device — the copy never claims medical measurement.

## Principles

1. physical accuracy before features;
2. pure, testable core math — no pixel hardcoding anywhere;
3. calibration UX a non-technical user can complete in under a minute.
