<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img src="assets/banner-dark.svg" alt="blood-sbe — FIX SBE v1.0 little-endian wire codec & CME MDP 3.0 incremental book refresh" width="100%" />
  </picture>
</div>

<p align="center">
  <strong>FIX SBE v1.0 little-endian wire codec &amp; CME MDP 3.0 incremental book refresh.</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/caps-none%20%5B%5D-dc2626?style=flat-square" alt="caps: []" />
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-97.70%25-238636?style=flat-square" alt="Mutation kill rate 97.70%" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#install">Quickstart</a> ·
  <a href="#quick-example">Demo</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="https://github.com/blood-finance">Blood Finance Org</a>
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production real-money funds — use synthetic data only.

## Wire-Level Edge Cases: CME `groupSize8Byte` Offset `7` & v2 Forward-Compat Skipping

Two real-world FIX SBE failure modes — CME's 8-byte repeating-group header and schema upgrades that append fields — are tested byte-for-byte in [`sbe_tests.blood`](sbe_tests.blood):

| Edge Case | Exact Wire Layout / Behavior (`sbe_tests.blood`) | Fail-Closed Guard |
| :--- | :--- | :--- |
| **CME MDP 3.0 `groupSize8Byte` (`53 B` packet)** | Offsets `17..25` = `1C 00 00 00 00 00 00 01` (`blockLength = 28` at `0..2`, 5 zero reserved bytes at `2..7`, **`numInGroup = 1` at offset `7`**) | Any non-zero reserved byte at offsets `2..6` -> `Error.InvalidHeader`; `7 B` truncated header -> `Error.Truncated` |
| **v2 Forward-Compat Extra-Byte Skip** | v2 `MDIncrementalRefreshBook` adds `+8 B` to root block (`block_length = 9 + 8`) and `+8 B` per `NoMDEntries` entry (`block_length = 28 + 8`); v2 `ExecutionReportSbe` adds `+16 B` root + `+8 B` per fill before `VarData` | v1 decoder skips unknown trailing root and per-entry bytes cleanly without corrupting `VarData`; under-sized block (`block_length - 1`, even with `0` entries) -> `Error.BlockLengthTooSmall` |
| **Group-Count Bomb Rejection** | `num_in_group = 65_535` on a tiny wire buffer | Rejected before pre-allocation with `Error.GroupCountExceeded` (`MAX_GROUP_ENTRIES = 1024`) |

Reproduce all schema-evolution, CME wire-vector, and cross-language benchmark checks locally with `blood test && ./bench/compare/run.sh`.

> Star `blood-sbe` to keep these CME `groupSize8Byte` and SBE schema-evolution test vectors handy.

## Install

```sh
blood pkg add github:blood-finance/blood-sbe@v0.1.0 --name blood_sbe
```

Or pin directly in `package.blood` with zero ambient capabilities:

```blood
deps: [
    Dep {
        name: "blood_sbe"
        source: .Git {
            url: "https://github.com/blood-finance/blood-sbe"
            tag: "v0.1.0"
        }
        caps: []
    }
]
```

```sh
blood pkg lock && blood map blood_sbe
```

## Quick Example

```blood
namespace example

pub fn roundtrip_md_book() -> u64 fails { blood_sbe.Error } {
    let book: blood_sbe.MDIncrementalRefreshBook = blood_sbe.MDIncrementalRefreshBook {
        transact_time_ns: 1_767_052_800_123_456_789u64,
        match_event_indicator: 0x81u8,
        entries: [
            blood_sbe.MDEntry {
                price: .Some(blood_sbe.Decimal64.new(524_750_000_000i64, -7i8)?),
                size: .Some(42i32),
                security_id: 42001i32,
                rpt_seq: 1001u32,
                num_orders: .Some(7i32),
                price_level: 1u8,
                update_action: blood_sbe.MDUpdateAction.New,
                entry_type: blood_sbe.MDEntryType.Bid,
            },
        ],
    }
    let wire: Vec<u8> = blood_sbe.encode_sbe_message(blood_sbe.SbeMessage.MDIncrementalRefreshBook(book))?
    match blood_sbe.decode_sbe_message(wire)? {
        .MDIncrementalRefreshBook(decoded) => decoded.entries.len()
        _ => 0
    }
}
```

## Verification & Performance Scorecard

Check/lint/test/fuzz verified on Blood `0.0.28` `#43475fb3`; baseline mutants/benchmarks measured on Apple M4 Max (`macos-arm64`, Blood `0.0.26` `#26b18274`; benchmark timings vary with CPU model and machine load):

| Axis | Verified Status (`Blood 0.0.28 #43475fb3` check/lint/test/fuzz; baseline mutants/benches `0.0.26`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production `needs {}` host services · zero floating-point arithmetic |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint findings (`{"lexicon": true}`) · **6/6** VM & `-O3` native · `--guard=underflow` · `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (**593** cases, **30** corpus, **996** edges) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **97.70%** (**85/87** killed, **0 unviable**, **0** timeouts) |
| **Native `-O3` Speed** | `decode_md_book_10_entries` (305B, 10 entries): **86.61 ns** (vs. Rust `-O3` owned-`Vec` **116.3 ns** — **1.34x faster**, Python `struct` **1,864.3 ns** — **21.5x faster**; exact checksum `1767058047748467318`) — see [bench/compare](bench/compare/README.md) |

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
./bench/compare/run.sh
```

| Benchmark | Sampled Median (`-O3`, `--samples 10 --min-ms 150`) | Peak RSS | Notes |
| :--- | ---: | ---: | :--- |
| `blood_sbe.bench_decode_md_book_10_entries` | **86.54 ns/iter** | 1.7 MiB | Full 305B 10-entry CME MDP 3.0 `MDIncrementalRefreshBook` decode (`groupSize8Byte` offset-7 layout; ~11.56M msgs/sec, ~115.6M entries/sec) |
| `blood_sbe.bench_roundtrip_execution_report` | **62.93 ns/iter** | 1.7 MiB | Full 3-fill `ExecutionReportSbe` encode + decode roundtrip (~15.89M roundtrips/sec) |

See [bench/compare/README.md](bench/compare/README.md) for the reproducible Rust `-O3` and Python stdlib comparison harness, checksum parity verification, and fairness caveats.

## Features (`v0.1.0`)

- **Zero host capabilities (`caps: []`) & zero floats:** Pure deterministic binary wire codec declaring `caps: []` with zero production `needs {}` services and exact fixed-point `Decimal64 { mantissa: i64, exponent: i8 }` (`mantissa == i64.MIN` sentinel maps to `.None`).
- **Core FIX SBE v1.0 wire framing (`wire.blood`):**
  - Little-endian FIX SBE v1.0 `MessageHeader` (8B: `block_length`, `template_id`, `schema_id`, `version`), standard 4-byte `GroupSizeEncoding` (`u16 block_length + u16 num_in_group`), CME MDP 3.0 8-byte `GroupSize8Encoding` (`groupSize8Byte`: `u16 block_length` at `0..2`, 5 zero-validated reserved padding bytes at `2..7`, `u8 num_in_group` at offset `7`; any non-zero reserved byte fails closed with `Error.InvalidHeader`), and `VarDataHeader` (`u16` or `u32` little-endian length prefix bounded by `MAX_VAR_DATA_LEN = 65_535`). *(FIX SBE v2.0 12-byte message headers are intentionally out of scope for `v0.1.0`.)*
  - Zero-allocation `Copy` `SbeReader` and `SbeWriter` covering all little-endian primitives (`u8`/`i8`, `u16`/`i16`, `u32`/`i32`, `u64`/`i64`), exact SBE null sentinels (`u8..u64::MAX`, `i8..i64::MIN` -> `Option<T>`, rejecting `.Some(NULL_*)` on write), right-null-padded printable fixed ASCII `char[N]`, and bounded UTF-8/raw `VarData`.
  - **Forward & backward schema-evolution safety:** Tracks `acting_block_length` and `acting_version` (`has_field_in_version`), cleanly skipping unknown trailing root-block bytes (`hdr.block_length > known_block_length`) and unknown per-entry repeating-group bytes (`grp.block_length > known_entry_block_length`) while rejecting under-sized blocks (`BlockLengthTooSmall`), non-zero `groupSize8Byte` reserved bytes (`InvalidHeader`), group count bombs (`num_in_group > MAX_GROUP_ENTRIES = 1024`), truncated buffers before pre-allocation, `VarData` OOB lengths, and trailing garbage in strict mode.
- **Realistic financial SBE templates (`templates.blood` — Schema ID `1`, Version `1`):**
  - **Template `1` (`MDIncrementalRefreshBook`):** CME MDP 3.0-style market-data refresh with `GroupSize8Encoding` (`groupSize8Byte`) repeating group `NoMDEntries` (`price: Option<Decimal64>`, `size: Option<i32>`, `security_id`, `rpt_seq`, `num_orders: Option<i32>`, `price_level`, `MDUpdateAction`, `MDEntryType`).
  - **Template `2` (`NewOrderSingleSbe`):** 20-byte `cl_ord_id`, 12-byte `account`, `security_id`, `Side`, `OrdType`, `TimeInForce`, `order_qty`, optional `Decimal64` `price`, `transact_time_ns`, plus variable-length UTF-8 `text`.
  - **Template `3` (`ExecutionReportSbe`):** Full execution state with `GroupSizeEncoding` repeating group `NoFills` (`fill_px: Decimal64`, `fill_qty`, `fill_exec_id`) and variable-length UTF-8 `reject_reason`.
  - **Unified `SbeMessage` dispatch:** `encode_sbe_message`, `decode_sbe_message` (strict EOF), and `decode_sbe_message_with_options(wire, strict_trailing)` for multi-message stream scanning.

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
