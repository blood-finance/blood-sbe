#!/usr/bin/env python3
"""Idiomatic Python stdlib baseline matching blood_sbe.bench_decode_md_book_10_entries."""

import statistics
import struct
import time

SBE_SCHEMA_ID = 1
SBE_SCHEMA_VERSION = 1
TEMPLATE_MD_INCREMENTAL_REFRESH_BOOK = 1
MD_BOOK_BLOCK_LENGTH = 9
MD_ENTRY_BLOCK_LENGTH = 28
NULL_I32 = -(1 << 31)
NULL_I64 = -(1 << 63)
U64_MASK = (1 << 64) - 1

HDR_STRUCT = struct.Struct("<HHHH")
ROOT_STRUCT = struct.Struct("<QB")
GRP8_STRUCT = struct.Struct("<H5sB")
ENTRY_STRUCT = struct.Struct("<qbiiIiBBB")
assert ENTRY_STRUCT.size == 28


def build_sample_wire() -> bytes:
    out = bytearray()
    out += HDR_STRUCT.pack(
        MD_BOOK_BLOCK_LENGTH,
        TEMPLATE_MD_INCREMENTAL_REFRESH_BOOK,
        SBE_SCHEMA_ID,
        SBE_SCHEMA_VERSION,
    )
    out += ROOT_STRUCT.pack(1_767_052_800_123_456_789, 0x81)
    out += GRP8_STRUCT.pack(MD_ENTRY_BLOCK_LENGTH, b"\x00\x00\x00\x00\x00", 10)
    for i in range(10):
        is_bid = i < 5
        level = (i + 1) if is_bid else (i - 4)
        px_mantissa = (
            524_750_000_000 - i * 25_000_000
            if is_bid
            else 524_775_000_000 + (i - 5) * 25_000_000
        )
        out += ENTRY_STRUCT.pack(
            px_mantissa,
            -7,
            10 + i * 5,
            42001,
            1000 + i,
            2 + i,
            level,
            i % 3,
            ord("0") if is_bid else ord("1"),
        )
    return bytes(out)


def decode_md_incremental_refresh(wire: bytes):
    n = len(wire)
    if n < 8:
        raise ValueError("truncated")
    block_length, template_id, schema_id, _version = HDR_STRUCT.unpack_from(wire, 0)
    if schema_id != SBE_SCHEMA_ID:
        raise ValueError("schema mismatch")
    if template_id != TEMPLATE_MD_INCREMENTAL_REFRESH_BOOK:
        raise ValueError("unknown template")
    if block_length < MD_BOOK_BLOCK_LENGTH:
        raise ValueError("block length too small")
    pos = 8
    if n - pos < block_length:
        raise ValueError("truncated root")
    transact_time_ns, match_event_indicator = ROOT_STRUCT.unpack_from(wire, pos)
    pos += block_length

    if n - pos < 8:
        raise ValueError("truncated group header")
    grp_block_len, grp_reserved, num_in_group = GRP8_STRUCT.unpack_from(wire, pos)
    pos += 8
    if grp_reserved != b"\x00\x00\x00\x00\x00":
        raise ValueError("invalid groupSize8Byte reserved bytes")
    if grp_block_len < MD_ENTRY_BLOCK_LENGTH:
        raise ValueError("group block length too small")
    if n - pos < num_in_group * grp_block_len:
        raise ValueError("truncated entries")

    entries = []
    for _ in range(num_in_group):
        mantissa, exponent, raw_size, sec_id, rpt_seq, raw_orders, level, ua, et = (
            ENTRY_STRUCT.unpack_from(wire, pos)
        )
        pos += grp_block_len
        if ua not in (0, 1, 2):
            raise ValueError("bad update_action")
        if et not in (48, 49):
            raise ValueError("bad entry_type")
        entries.append(
            (
                None if mantissa == NULL_I64 else (mantissa, exponent),
                None if raw_size == NULL_I32 else raw_size,
                sec_id,
                rpt_seq,
                None if raw_orders == NULL_I32 else raw_orders,
                level,
                ua,
                et,
            )
        )
    if pos != n:
        raise ValueError("trailing bytes")
    return (transact_time_ns, match_event_indicator, entries)


def md_book_checksum(msg) -> int:
    transact_time_ns, match_event_indicator, entries = msg
    acc = (transact_time_ns + match_event_indicator) & U64_MASK
    for price, size, _sec_id, rpt_seq, _orders, level, _ua, _et in entries:
        if price is not None:
            acc = (acc + (price[0] & U64_MASK)) & U64_MASK
        if size is not None:
            acc = (acc + (size & U64_MASK)) & U64_MASK
        acc = (acc + rpt_seq) & U64_MASK
        acc = (acc + level) & U64_MASK
    return acc


if __name__ == "__main__":
    wire = build_sample_wire()
    assert len(wire) == 305
    assert wire[17:25] == bytes([0x1C, 0, 0, 0, 0, 0, 0, 10])
    decoded = decode_md_incremental_refresh(wire)
    cksum = md_book_checksum(decoded)
    assert len(decoded[2]) == 10
    assert cksum == 1_767_058_047_748_467_318
    for _ in range(2_000):
        decode_md_incremental_refresh(wire)
    vals = []
    iters = 20_000
    for _ in range(15):
        t0 = time.perf_counter_ns()
        for _ in range(iters):
            decode_md_incremental_refresh(wire)
        vals.append((time.perf_counter_ns() - t0) / iters)
    print(
        f"python_decode_md_book_10_entries: median={statistics.median(vals):.1f} ns/iter "
        f"(wire={len(wire)}B, checksum={cksum})"
    )
