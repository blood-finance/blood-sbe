# Security Policy (`blood-sbe`)

> **Pre-Alpha / Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Do not deploy in production trading, market-data, or order-routing systems without an independent security and protocol audit.

## Security Scope

High-priority issues for `blood-sbe` include:
- Repeating-group allocation bombs (`num_in_group > MAX_GROUP_ENTRIES` or pre-allocation before remaining-byte bounds verification)
- Variable-length data (`VarData`) out-of-bounds length prefixes (`> MAX_VAR_DATA_LEN` or exceeding remaining buffer length)
- Schema-evolution desynchronization (mishandled `acting_block_length`, `group.block_length`, under-sized blocks, or trailing-byte smuggling)
- SBE null-sentinel confusion (`u8..u64::MAX`, `i8..i64::MIN`, `Decimal64` `i64::MIN`) or fixed-ASCII NUL/control-byte smuggling
- Decoder traps, panics, OOB reads, or integer overflows/underflows on arbitrary or truncated wire bytes

## Private Disclosure

Do **not** file public issues for security bugs. Report privately via **GitHub Security Advisories** ("Security" -> "Report a vulnerability") with a minimal reproducer.
