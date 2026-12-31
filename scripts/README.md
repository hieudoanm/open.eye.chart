# scripts

Helper scripts for `open.eye.chart`. Run from the repository root unless
noted otherwise.

## `install-local.sh`

Build Open Eye Chart from source and install into /Applications (or
~/Applications).

## `install.sh`

Download and install the prebuilt artifacts from the latest GitHub Release
(`curl | sh`-style installer).

## `package-app.sh`

Package the Open Eye Chart app bundles into per-architecture DMGs (arm64
and x86_64) under `target/dist`.

## `release.sh`

Package Open Eye Chart and publish a GitHub release with checksums.

## `render-tray-icons.swift`

Render an SF Symbol into raw RGBA bytes for embedding as a tray template icon.
