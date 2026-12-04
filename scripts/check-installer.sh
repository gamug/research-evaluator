#!/usr/bin/env bash
# Checks that the installer exists and prints its size. Exits 1 when it is missing. Above 160 MB
# it prints a warning: the size is an aspiration, not a gate, and the warning goes in the
# completion note to the product owner. The limit was 20 MB until adr-019 added the local
# embedding model (about 118 MB) and the ONNX runtime.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

installer="$(ls -t src-tauri/target/release/bundle/nsis/*-setup.exe 2>/dev/null | head -n 1 || true)"
if [ -z "$installer" ]; then
  echo "No installer found in src-tauri/target/release/bundle/nsis/. Run scripts/build-installer.sh first." >&2
  exit 1
fi

bytes="$(wc -c < "$installer" | tr -d ' ')"
mb="$(awk -v b="$bytes" 'BEGIN { printf "%.1f", b / 1048576 }')"
echo "$installer: $mb MB"
if awk -v b="$bytes" 'BEGIN { exit !(b > 160 * 1048576) }'; then
  echo "WARNING: the installer is larger than 160 MB ($mb MB). The target is an aspiration, not a gate; report it to the product owner."
fi
