// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
use super::*;
use std::io::{BufRead, BufReader, Read};

const ROWS: usize = 634_583;
const BANDS: usize = 1_791;
const BLOCK_ROWS: usize = 30_000;

pub(in crate::delegates) fn static_ir(files: &[BrowserFile], source_index: usize) -> Result<Block> {
    count(files, 1)?;
    check(
        source_index < ROWS.div_ceil(BLOCK_ROWS),
        "Invalid IRtoMol source index",
    )?;
    let mut archive = zip(&files[0])?;
    let member = archive
        .by_name("IRtoMol/data/ir_data.pkl")
        .map_err(invalid)?;
    check(
        member.size() == 9_138_745_425,
        "Unexpected IRtoMol archive edition",
    )?;
    let start = source_index * BLOCK_ROWS;
    let end = (start + BLOCK_ROWS).min(ROWS);
    let x = literal_spectra(BufReader::new(member), start..end, ROWS, BANDS)?;
    Ok(Block {
        name: format!("X{}", source_index + 1),
        axis: (400..3982).step_by(2).map(f64::from).collect(),
        x,
        metadata: vec![(
            "observation_id".into(),
            (start..end)
                .map(|row| format!("X{}:{}", source_index + 1, row + 1))
                .collect(),
        )],
        targets: Vec::new(),
    })
}

fn integer<const N: usize>(source: &mut impl Read) -> Result<u64> {
    let mut bytes = [0; 8];
    source.read_exact(&mut bytes[..N]).map_err(invalid)?;
    Ok(u64::from_le_bytes(bytes))
}

fn discard(source: &mut impl Read, len: u64) -> Result<()> {
    let copied = std::io::copy(&mut source.take(len), &mut std::io::sink()).map_err(invalid)?;
    check(copied == len, "Truncated IRtoMol literal")
}

fn discard_line(source: &mut impl BufRead) -> Result<()> {
    loop {
        let buf = source.fill_buf().map_err(invalid)?;
        let len = buf.len();
        check(len != 0, "Truncated IRtoMol text opcode")?;
        if let Some(position) = buf.iter().position(|&b| b == b'\n') {
            source.consume(position + 1);
            return Ok(());
        }
        source.consume(len);
    }
}

/// The pinned protocol-5 archive stores its values in literal bytearrays.
/// Opcode arguments are bounded or consumed without allocation. No object is
/// deserialized, no import is resolved, and no stored function is called.
fn literal_spectra(
    mut source: impl BufRead,
    selected: std::ops::Range<usize>,
    expected_rows: usize,
    bands: usize,
) -> Result<Vec<Vec<f64>>> {
    let mut x = Vec::with_capacity(selected.len());
    let mut raw = vec![0_u8; bands * 8];
    let mut vectors = 0;
    let mut widths = 0;
    let mut indices = 0;
    let mut seen_column = false;
    let mut check_type = false;
    loop {
        let opcode = integer::<1>(&mut source)? as u8;
        match opcode {
            // FRAME and MEMOIZE carry no spectral values.
            0x95 => {
                integer::<8>(&mut source)?;
                continue;
            }
            0x94 => continue,
            _ => {}
        }
        if check_type {
            let (expected, index) = match vectors {
                1 | 439223 | 605391 => (b'h', 24),
                0..439223 => (b'j', 837387),
                439223..605391 => (b'j', 2594281),
                _ => (b'j', 3258957),
            };
            check(opcode == expected, "Unexpected IRtoMol vector type opcode")?;
            let current = if opcode == b'h' {
                integer::<1>(&mut source)?
            } else {
                integer::<4>(&mut source)?
            };
            check(current == index, "Unexpected IRtoMol vector type reference")?;
            check_type = false;
            continue;
        }
        match opcode {
            0x96 => {
                let size = integer::<8>(&mut source)?;
                if vectors == expected_rows {
                    check(
                        widths == vectors && indices == 0 && size == (expected_rows * 8) as u64,
                        "Unexpected IRtoMol row index",
                    )?;
                    discard(&mut source, size)?;
                    indices += 1;
                } else {
                    check(
                        widths == vectors && size == raw.len() as u64,
                        "Unexpected IRtoMol vector length",
                    )?;
                    source.read_exact(&mut raw).map_err(invalid)?;
                    let values = raw
                        .as_chunks::<8>()
                        .0
                        .iter()
                        .map(|bytes| f64::from_le_bytes(*bytes));
                    if selected.contains(&vectors) {
                        let row: Vec<_> = values.collect();
                        check(
                            row.iter().all(|value| value.is_finite()),
                            "Nonfinite IRtoMol spectrum",
                        )?;
                        x.push(row);
                    } else {
                        check(
                            values.into_iter().all(f64::is_finite),
                            "Nonfinite IRtoMol spectrum",
                        )?;
                    }
                    vectors += 1;
                    check_type = true;
                }
            }
            b'M' => {
                check(
                    integer::<2>(&mut source)? == bands as u64 && widths + 1 == vectors,
                    "Unexpected IRtoMol coordinate count",
                )?;
                widths += 1;
            }
            0x8c => {
                let len = integer::<1>(&mut source)? as usize;
                let mut value = [0_u8; 255];
                source.read_exact(&mut value[..len]).map_err(invalid)?;
                seen_column |= &value[..len] == b"spectra";
            }
            b'.' => break,
            // Consume scalar, binary string, record and container arguments.
            0x80 | b'K' | b'h' | b'q' | 0x82 => discard(&mut source, 1)?,
            0x83 => discard(&mut source, 2)?,
            b'J' | b'j' | b'r' | 0x84 => discard(&mut source, 4)?,
            b'G' => discard(&mut source, 8)?,
            b'C' | b'U' | 0x8a => {
                let len = integer::<1>(&mut source)?;
                discard(&mut source, len)?;
            }
            b'B' | b'T' | b'X' | 0x8b => {
                let len = integer::<4>(&mut source)?;
                discard(&mut source, len)?;
            }
            0x8d | 0x8e => {
                let len = integer::<8>(&mut source)?;
                discard(&mut source, len)?;
            }
            b'F' | b'I' | b'L' | b'S' | b'V' | b'g' | b'p' | b'P' => discard_line(&mut source)?,
            b'c' | b'i' => {
                discard_line(&mut source)?;
                discard_line(&mut source)?;
            }
            b'(' | b')' | b'N' | b'R' | b'a' | b']' | b'e' | b'}' | b'd' | b's' | b'u' | b'b'
            | b't' | b'0' | b'1' | b'2' | b'Q' | b'l' | b'o' | 0x81 | 0x85 | 0x86 | 0x87 | 0x88
            | 0x89 | 0x8f | 0x90 | 0x91 | 0x92 | 0x93 | 0x97 | 0x98 => {}
            _ => return Err(invalid("Unexpected IRtoMol literal opcode")),
        }
    }
    check(
        seen_column
            && widths == expected_rows
            && vectors == expected_rows
            && indices == 1
            && x.len() == selected.len()
            && source.fill_buf().map_err(invalid)?.is_empty(),
        "Incomplete IRtoMol literal stream",
    )?;
    Ok(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn irtomol_reads_literals_and_never_resolves_types() {
        let mut bytes = vec![0x80, 5, 0x8c, 7];
        bytes.extend_from_slice(b"spectra");
        bytes.push(0x96);
        bytes.extend_from_slice(&16_u64.to_le_bytes());
        bytes.extend_from_slice(&1.0_f64.to_le_bytes());
        bytes.extend_from_slice(&2.0_f64.to_le_bytes());
        let type_opcode = bytes.len();
        bytes.extend_from_slice(&[b'h', 24, b'M', 2, 0, 0x96]);
        bytes.extend_from_slice(&8_u64.to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.push(b'.');
        assert_eq!(
            literal_spectra(Cursor::new(&bytes), 0..1, 1, 2).unwrap(),
            [vec![1.0, 2.0]]
        );
        bytes[type_opcode] = b'R';
        assert!(literal_spectra(Cursor::new(&bytes), 0..1, 1, 2).is_err());
    }
}
