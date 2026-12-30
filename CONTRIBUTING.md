# Contributing to `blood-sbe`

`blood-sbe` is a zero-capability (`caps: []`) FIX Simple Binary Encoding (FIX SBE v1.0 — CME MDP 3.0 `groupSize8Byte` & LMAX-style) wire codec, schema-evolution-safe reader/writer, and typed financial message library written in Blood.

## Non-Negotiable Invariants

- **`caps: []` stays empty:** Pure binary wire codec with zero `.Net`, `.Fs`, `.Clock`, or `.Process` host capabilities and zero production `needs {}` services.
- **Zero floating-point arithmetic:** All prices use exact fixed-point integer `Decimal64` (`mantissa: i64`, `exponent: i8`, `mantissa == i64.MIN` sentinel for `.None`).
- **Strict fail-closed wire framing & schema evolution:** Enforce little-endian fixed offsets, exact SBE null sentinels (`u8..u64::MAX`, `i8..i64::MIN`), forward-compatible unknown root-block and repeating-group entry byte skipping, `MAX_GROUP_ENTRIES = 1024`, `MAX_VAR_DATA_LEN = 65_535`, strict trailing-byte rejection, and zero traps on arbitrary or truncated input.
- **Keep benchmarks in `bench_tests.blood`:** So downstream `caps: []` consumers pass `blood check`.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
blood-mutants --repo . --workers 4 --fail-under 85
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
