use std::hint::black_box;
use std::time::Instant;

const SBE_SCHEMA_ID: u16 = 1;
const SBE_SCHEMA_VERSION: u16 = 1;
const TEMPLATE_MD_INCREMENTAL_REFRESH_BOOK: u16 = 1;
const MD_BOOK_BLOCK_LENGTH: u16 = 9;
const MD_ENTRY_BLOCK_LENGTH: u16 = 28;
const NULL_I32: i32 = i32::MIN;
const NULL_I64: i64 = i64::MIN;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Decimal64 {
    mantissa: i64,
    exponent: i8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MDUpdateAction {
    New,
    Change,
    Delete,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MDEntryType {
    Bid,
    Offer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct MDEntry {
    price: Option<Decimal64>,
    size: Option<i32>,
    security_id: i32,
    rpt_seq: u32,
    num_orders: Option<i32>,
    price_level: u8,
    update_action: MDUpdateAction,
    entry_type: MDEntryType,
}

struct MDIncrementalRefreshBook {
    transact_time_ns: u64,
    match_event_indicator: u8,
    entries: Vec<MDEntry>,
}

#[inline]
fn read_u8(wire: &[u8], pos: &mut usize) -> Result<u8, &'static str> {
    if *pos >= wire.len() {
        return Err("truncated");
    }
    let v = wire[*pos];
    *pos += 1;
    Ok(v)
}

#[inline]
fn read_i8(wire: &[u8], pos: &mut usize) -> Result<i8, &'static str> {
    Ok(read_u8(wire, pos)? as i8)
}

#[inline]
fn read_u16_le(wire: &[u8], pos: &mut usize) -> Result<u16, &'static str> {
    if wire.len() - *pos < 2 {
        return Err("truncated");
    }
    let v = u16::from_le_bytes([wire[*pos], wire[*pos + 1]]);
    *pos += 2;
    Ok(v)
}

#[inline]
fn read_u32_le(wire: &[u8], pos: &mut usize) -> Result<u32, &'static str> {
    if wire.len() - *pos < 4 {
        return Err("truncated");
    }
    let v = u32::from_le_bytes([wire[*pos], wire[*pos + 1], wire[*pos + 2], wire[*pos + 3]]);
    *pos += 4;
    Ok(v)
}

#[inline]
fn read_i32_le(wire: &[u8], pos: &mut usize) -> Result<i32, &'static str> {
    Ok(read_u32_le(wire, pos)? as i32)
}

#[inline]
fn read_u64_le(wire: &[u8], pos: &mut usize) -> Result<u64, &'static str> {
    if wire.len() - *pos < 8 {
        return Err("truncated");
    }
    let v = u64::from_le_bytes([
        wire[*pos],
        wire[*pos + 1],
        wire[*pos + 2],
        wire[*pos + 3],
        wire[*pos + 4],
        wire[*pos + 5],
        wire[*pos + 6],
        wire[*pos + 7],
    ]);
    *pos += 8;
    Ok(v)
}

#[inline]
fn read_i64_le(wire: &[u8], pos: &mut usize) -> Result<i64, &'static str> {
    Ok(read_u64_le(wire, pos)? as i64)
}

fn decode_md_incremental_refresh(wire: &[u8]) -> Result<MDIncrementalRefreshBook, &'static str> {
    let mut pos = 0usize;
    let block_length = read_u16_le(wire, &mut pos)?;
    let template_id = read_u16_le(wire, &mut pos)?;
    let schema_id = read_u16_le(wire, &mut pos)?;
    let _version = read_u16_le(wire, &mut pos)?;

    if schema_id != SBE_SCHEMA_ID {
        return Err("schema mismatch");
    }
    if template_id != TEMPLATE_MD_INCREMENTAL_REFRESH_BOOK {
        return Err("unknown template");
    }
    if block_length < MD_BOOK_BLOCK_LENGTH {
        return Err("block length too small");
    }
    if wire.len() - pos < block_length as usize {
        return Err("truncated");
    }
    let root_end = pos + block_length as usize;
    let transact_time_ns = read_u64_le(wire, &mut pos)?;
    let match_event_indicator = read_u8(wire, &mut pos)?;
    pos = root_end;

    let grp_block_len = read_u16_le(wire, &mut pos)?;
    if wire.len() - pos < 6 {
        return Err("truncated group header");
    }
    if wire[pos] != 0
        || wire[pos + 1] != 0
        || wire[pos + 2] != 0
        || wire[pos + 3] != 0
        || wire[pos + 4] != 0
    {
        return Err("invalid groupSize8Byte reserved bytes");
    }
    let num_in_group = wire[pos + 5];
    pos += 6;

    if grp_block_len < MD_ENTRY_BLOCK_LENGTH {
        return Err("group block length too small");
    }
    let count = num_in_group as usize;
    let entry_width = grp_block_len as usize;
    if wire.len() - pos < count * entry_width {
        return Err("truncated group");
    }

    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let entry_end = pos + entry_width;
        let mantissa = read_i64_le(wire, &mut pos)?;
        let exponent = read_i8(wire, &mut pos)?;
        let price = if mantissa == NULL_I64 {
            None
        } else {
            Some(Decimal64 { mantissa, exponent })
        };
        let raw_size = read_i32_le(wire, &mut pos)?;
        let size = if raw_size == NULL_I32 { None } else { Some(raw_size) };
        let security_id = read_i32_le(wire, &mut pos)?;
        let rpt_seq = read_u32_le(wire, &mut pos)?;
        let raw_num_orders = read_i32_le(wire, &mut pos)?;
        let num_orders = if raw_num_orders == NULL_I32 { None } else { Some(raw_num_orders) };
        let price_level = read_u8(wire, &mut pos)?;
        let update_action = match read_u8(wire, &mut pos)? {
            0 => MDUpdateAction::New,
            1 => MDUpdateAction::Change,
            2 => MDUpdateAction::Delete,
            _ => return Err("bad update_action"),
        };
        let entry_type = match read_u8(wire, &mut pos)? {
            b'0' => MDEntryType::Bid,
            b'1' => MDEntryType::Offer,
            _ => return Err("bad entry_type"),
        };
        pos = entry_end;
        entries.push(MDEntry {
            price,
            size,
            security_id,
            rpt_seq,
            num_orders,
            price_level,
            update_action,
            entry_type,
        });
    }
    if pos != wire.len() {
        return Err("trailing bytes");
    }
    Ok(MDIncrementalRefreshBook {
        transact_time_ns,
        match_event_indicator,
        entries,
    })
}

fn build_sample_wire() -> Vec<u8> {
    let mut w = Vec::with_capacity(305);
    w.extend_from_slice(&MD_BOOK_BLOCK_LENGTH.to_le_bytes());
    w.extend_from_slice(&TEMPLATE_MD_INCREMENTAL_REFRESH_BOOK.to_le_bytes());
    w.extend_from_slice(&SBE_SCHEMA_ID.to_le_bytes());
    w.extend_from_slice(&SBE_SCHEMA_VERSION.to_le_bytes());

    w.extend_from_slice(&1_767_052_800_123_456_789u64.to_le_bytes());
    w.push(0x81u8);

    // Official CME MDP 3.0 groupSize8Byte: u16 blockLength + 5 zero bytes + u8 numInGroup at offset 7
    w.extend_from_slice(&MD_ENTRY_BLOCK_LENGTH.to_le_bytes());
    w.extend_from_slice(&[0u8; 5]);
    w.push(10u8);

    for i in 0u64..10u64 {
        let is_bid = i < 5;
        let level = if is_bid { (i + 1) as u8 } else { (i - 4) as u8 };
        let px_mantissa: i64 = if is_bid {
            524_750_000_000i64 - (i as i64) * 25_000_000i64
        } else {
            524_775_000_000i64 + ((i - 5) as i64) * 25_000_000i64
        };
        w.extend_from_slice(&px_mantissa.to_le_bytes());
        w.push((-7i8) as u8);
        w.extend_from_slice(&((10 + i * 5) as i32).to_le_bytes());
        w.extend_from_slice(&42001i32.to_le_bytes());
        w.extend_from_slice(&((1000 + i) as u32).to_le_bytes());
        w.extend_from_slice(&((2 + i) as i32).to_le_bytes());
        w.push(level);
        w.push((i % 3) as u8);
        w.push(if is_bid { b'0' } else { b'1' });
    }
    w
}

fn md_book_checksum(msg: &MDIncrementalRefreshBook) -> u64 {
    let mut acc = msg.transact_time_ns.wrapping_add(msg.match_event_indicator as u64);
    for e in &msg.entries {
        if let Some(px) = e.price {
            acc = acc.wrapping_add(px.mantissa as u64);
        }
        if let Some(sz) = e.size {
            acc = acc.wrapping_add(sz as u64);
        }
        acc = acc.wrapping_add(e.rpt_seq as u64);
        acc = acc.wrapping_add(e.price_level as u64);
    }
    acc
}

fn main() {
    let wire = build_sample_wire();
    assert_eq!(wire.len(), 305);
    assert_eq!(&wire[17..25], &[0x1C, 0, 0, 0, 0, 0, 0, 10]);
    let check = decode_md_incremental_refresh(&wire).unwrap();
    let cksum = md_book_checksum(&check);
    assert_eq!(check.entries.len(), 10);
    assert_eq!(cksum, 1_767_058_047_748_467_318u64);

    for _ in 0..20_000 {
        black_box(decode_md_incremental_refresh(black_box(&wire)).unwrap());
    }
    let samples = 15;
    let iters = 500_000;
    let mut vals = Vec::with_capacity(samples);
    let mut acc = 0u64;
    for _ in 0..samples {
        let t0 = Instant::now();
        for _ in 0..iters {
            let d = decode_md_incremental_refresh(black_box(&wire)).unwrap();
            acc = acc.wrapping_add(md_book_checksum(&d));
        }
        vals.push(t0.elapsed().as_nanos() as f64 / iters as f64);
    }
    black_box(acc);
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!(
        "rust_decode_md_book_10_entries: median={:.1} ns/iter (wire={}B, checksum={})",
        vals[samples / 2],
        wire.len(),
        cksum
    );
}
