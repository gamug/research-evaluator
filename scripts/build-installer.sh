#!/usr/bin/env bash
# Builds the Windows installer (NSIS) and prints where it is. Run from anywhere in the repository.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

pnpm tauri build

installer="$(ls -t src-tauri/target/release/bundle/nsis/*-setup.exe 2>/dev/null | head -n 1 || true)"
if [ -z "$installer" ]; then
  echo "The build finished but no installer was found in src-tauri/target/release/bundle/nsis/." >&2
  exit 1
fi
echo "Installer: $root/$installer"
