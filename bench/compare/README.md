# `blood-sbe` — Cross-Language Comparison Harness

Reproducible apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`)** and **Python `3.12.11` (`stdlib struct`)** decoding the byte-for-byte identical 305-byte 10-entry FIX SBE v1.0 / CME MDP 3.0-style `MDIncrementalRefreshBook` message (`groupSize8Byte` with `numInGroup` at byte offset 7).

## How to Reproduce

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max)

| Workload | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`) | Python `3.12.11` (`struct`) | Honest Takeaway |
| :--- | ---: | ---: | ---: | :--- |
| **Decode 10-entry `MDIncrementalRefreshBook`** *(305B LE FIX SBE v1.0 frame: 8B `MessageHeader` + 9B root block + 8B CME `groupSize8Byte` with 5 zero-validated reserved bytes and `numInGroup` at offset 7 + 10 × 28B `MDEntry` with SBE null-sentinel decoding, enum validation, schema-evolution block checks, and owned `Vec`/list construction)* | **86.61 ns** (~11.55M/s) | **116.3 ns** (~8.60M/s) | 1,864.3 ns (~536k/s) | Pre-alpha Blood is **1.34x faster than idiomatic owned-`Vec` Rust `-O3`** and **21.5x faster than Python `struct`**, with exact cross-language checksum parity (`1767058047748467318`). |

## Fairness & Caveats

- **Exact wire & checksum parity:** All three implementations decode the **byte-for-byte identical** 305-byte FIX SBE v1.0 packet (8B `MessageHeader` + 9B root block + 8B CME `groupSize8Byte` `1C 00 00 00 00 00 00 0A` + 10 `MDEntry` elements) and assert the exact same 64-bit wrapping checksum (`1767058047748467318`) over `transact_time_ns`, `match_event_indicator`, every entry's `price.mantissa`, `size`, `rpt_seq`, and `price_level`.
- **Owned-`Vec` allocation caveat:** Both `blood_sbe.decode_md_incremental_refresh` and the Rust baseline allocate and return an owned `Vec<MDEntry>` (`with_capacity(10)`) per packet. On macOS, Rust's default `System` allocator hits `malloc`/`free` every iteration for the 10-entry buffer, whereas Blood's runtime allocator reuses short-lived buffers with lower per-call overhead. A zero-allocation streaming/cursor decoder (iterating directly over `&[u8]` or reusing a caller-owned `&mut Vec<MDEntry>` / stack array) would eliminate per-packet allocation in **both** Rust and Blood and run substantially faster (~15–30 ns).
- **Schema-evolution & reserved-byte checks included everywhere:** All three implementations enforce `schema_id`, `template_id`, minimum root and group `block_length`, all 5 zero reserved bytes in CME `groupSize8Byte`, forward-compatible unknown-byte skipping (`pos = root_end` / `pos = entry_end`), SBE null sentinels (`i64::MIN`, `i32::MIN`), enum tag validation, and strict trailing-byte rejection.
