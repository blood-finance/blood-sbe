#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$DIR/../.." && pwd)"
BLOOD_BIN="${BLOOD_BIN:-$(command -v blood || echo "$HOME/.blood/bin/blood")}"
RUSTC_BIN="${RUSTC_BIN:-$(command -v rustc || echo "$HOME/.cargo/bin/rustc")}"

echo "=== Environment ==="
sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -m
"$BLOOD_BIN" --version
"$RUSTC_BIN" --version
python3 --version

echo -e "\n=== Blood (-O3) ==="
(cd "$ROOT" && "$BLOOD_BIN" bench --samples 15 --min-ms 150)

echo -e "\n=== Rust (-C opt-level=3) ==="
TMP_BIN="$(mktemp /tmp/sbe_bench_rs.XXXXXX)"
trap 'rm -f "$TMP_BIN"' EXIT
"$RUSTC_BIN" --edition 2021 -C opt-level=3 "$DIR/sbe_bench.rs" -o "$TMP_BIN"
"$TMP_BIN"

echo -e "\n=== Python (stdlib struct) ==="
python3 "$DIR/sbe_bench.py"
