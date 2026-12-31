#!/usr/bin/env bash
# Build Open Eye Chart from source and install into /Applications (or ~/Applications).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$ROOT/scripts/package-app.sh"

DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi
rm -rf "$DEST/OpenEyeChart.app"
cp -R "$ROOT/target/dist/OpenEyeChart.app" "$DEST/OpenEyeChart.app"
xattr -dr com.apple.quarantine "$DEST/OpenEyeChart.app" 2>/dev/null || true
echo "Installed $DEST/OpenEyeChart.app"
