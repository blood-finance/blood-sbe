# `blood-sbe` — Agent & Contributor Guide

FIX Simple Binary Encoding (SBE v1.0) little-endian codec with CME MDP 3.0 `groupSize8Byte`, null sentinels, and forward-compat schema evolution (`caps: []`). (Verified on Blood `0.0.28`.)

## 1. Fast Orientation
```sh
blood map .                  # Package modules & public symbols
blood show blood_sbe.Error  # Inspect typed error / core definitions
```

## 2. File Map
- `wire.blood` — Little-endian cursor, block-length skipping, repeating groups, and var-data bounds checks
- `templates.blood` — Typed CME MDP 3.0 / SBE message templates and null-sentinel helpers
- `sbe_tests.blood / bench_tests.blood` — Roundtrip, forward-compat evolution, fuzz, and benchmark suites

## 3. Hard Invariants
- Strict `caps: []` and zero floats.
- Respect `blockLength` for forward-compatible schema evolution and fail closed on truncated or oversized repeating groups.
- Keep `bench_*` functions strictly in `bench_tests.blood` and `blood lint` at `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```
