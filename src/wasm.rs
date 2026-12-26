use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{DumpOptions, hex_dump, hex_revert};

/// Produces a canonical or plain hex dump from text.
#[wasm_bindgen]
pub fn dump_text(input: &str, cols: usize, group_size: usize, plain: bool) -> String {
    let opts = DumpOptions {
        cols: cols.clamp(1, 32),
        group_size: group_size.clamp(1, 16),
        limit: None,
        seek: 0,
        plain,
    };
    let mut out = Vec::new();
    let _ = hex_dump(Cursor::new(input.as_bytes()), &mut out, opts);
    String::from_utf8_lossy(&out).into_owned()
}

/// Produces a canonical or plain hex dump from arbitrary binary bytes.
#[wasm_bindgen]
pub fn dump_bytes(input: &[u8], cols: usize, group_size: usize, plain: bool) -> String {
    let opts = DumpOptions {
        cols: cols.clamp(1, 32),
        group_size: group_size.clamp(1, 16),
        limit: None,
        seek: 0,
        plain,
    };
    let mut out = Vec::new();
    let _ = hex_dump(Cursor::new(input), &mut out, opts);
    String::from_utf8_lossy(&out).into_owned()
}

/// Reverses a canonical or plain hex dump back into UTF-8 lossy text.
#[wasm_bindgen]
pub fn revert_hex(input: &str, plain: bool) -> String {
    let mut out = Vec::new();
    let _ = hex_revert(Cursor::new(input.as_bytes()), &mut out, plain);
    String::from_utf8_lossy(&out).into_owned()
}
