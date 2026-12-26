use std::io::{self, BufRead, Read, Write};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy)]
pub struct DumpOptions {
    pub cols: usize,
    pub group_size: usize,
    pub limit: Option<usize>,
    pub seek: u64,
    pub plain: bool,
}

impl Default for DumpOptions {
    fn default() -> Self {
        Self {
            cols: 16,
            group_size: 2,
            limit: None,
            seek: 0,
            plain: false,
        }
    }
}

/// Formats binary bytes as canonical xxd hex dump (or plain continuous hex with -p).
pub fn hex_dump<R: Read, W: Write>(
    mut reader: R,
    writer: &mut W,
    opts: DumpOptions,
) -> io::Result<()> {
    let cols = opts.cols.max(1);
    let group = opts.group_size.max(1);

    // Skip `seek` bytes if requested
    if opts.seek > 0 {
        let mut skipped = reader.by_ref().take(opts.seek);
        io::copy(&mut skipped, &mut io::sink())?;
    }

    let mut offset = opts.seek;
    let mut remaining = opts.limit.unwrap_or(usize::MAX);
    let mut buf = vec![0u8; cols];

    while remaining > 0 {
        let to_read = cols.min(remaining);
        let n = read_full(&mut reader, &mut buf[..to_read])?;
        if n == 0 {
            break;
        }
        remaining = remaining.saturating_sub(n);

        if opts.plain {
            for &b in &buf[..n] {
                write!(writer, "{b:02x}")?;
            }
            writeln!(writer)?;
        } else {
            write!(writer, "{offset:08x}: ")?;
            for (i, &byte) in buf.iter().enumerate().take(cols) {
                if i < n {
                    write!(writer, "{byte:02x}")?;
                } else {
                    write!(writer, "  ")?;
                }
                if (i + 1) % group == 0 {
                    write!(writer, " ")?;
                }
            }
            write!(writer, " ")?;
            for &b in &buf[..n] {
                let ch = if (0x20..=0x7E).contains(&b) {
                    b as char
                } else {
                    '.'
                };
                write!(writer, "{ch}")?;
            }
            writeln!(writer)?;
        }

        offset += n as u64;
    }

    Ok(())
}

fn read_full<R: Read>(reader: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        let n = reader.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}

/// Reverses a canonical or plain xxd hex dump back into raw binary bytes.
pub fn hex_revert<R: BufRead, W: Write>(
    mut reader: R,
    writer: &mut W,
    plain: bool,
) -> io::Result<()> {
    let mut line = String::new();
    let mut out = Vec::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let hex_section = if plain {
            trimmed
        } else if let Some((_, after_colon)) = trimmed.split_once(':') {
            // Canonical xxd separates the hex columns from the ASCII preview by two spaces.
            after_colon.trim_start().split("  ").next().unwrap_or("")
        } else {
            trimmed
        };

        let nibbles: Vec<u8> = hex_section
            .bytes()
            .filter(|b| b.is_ascii_hexdigit())
            .map(hex_val)
            .collect();

        for pair in nibbles.as_chunks::<2>().0 {
            out.push((pair[0] << 4) | pair[1]);
        }
    }

    writer.write_all(&out)
}

fn hex_val(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trips_canonical_and_plain_hex() {
        let payload = b"Hello, xxd!\x00\xff\n";
        let mut dump = Vec::new();
        hex_dump(Cursor::new(payload), &mut dump, DumpOptions::default()).unwrap();
        let dump_str = String::from_utf8(dump.clone()).unwrap();
        assert!(dump_str.starts_with("00000000: 4865 6c6c"));
        assert!(dump_str.contains("Hello, xxd!..."));

        let mut restored = Vec::new();
        hex_revert(Cursor::new(dump), &mut restored, false).unwrap();
        assert_eq!(restored, payload);

        let mut plain_dump = Vec::new();
        hex_dump(
            Cursor::new(payload),
            &mut plain_dump,
            DumpOptions {
                plain: true,
                ..Default::default()
            },
        )
        .unwrap();
        let mut plain_restored = Vec::new();
        hex_revert(Cursor::new(plain_dump), &mut plain_restored, true).unwrap();
        assert_eq!(plain_restored, payload);
    }
}
