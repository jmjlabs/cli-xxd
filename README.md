# cli-xxd

A bidirectional hexadecimal dump and binary reconstruction tool in Rust. Supports canonical offset + grouped hex + ASCII preview output, configurable columns (`-c`), grouping (`-g`), byte limits (`-l`), seek offsets (`-s`), plain hex (`-p`), and reverse binary decoding (`-r`).

---

## Architecture

```text
  Forward Dump:  binary stream --> [ seek (-s) -> chunk(cols) ]
                                         |
                                         v
                      00000000: 4865 6c6c 6f21  Hello!  (or plain -p)

  Reverse (-r):  hex text lines --> [ strip offset & ASCII preview ]
                                         |
                                         v
                      [ nibble pair packing: (hi << 4) | lo ] --> raw bytes
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `DumpOptions`, streaming `hex_dump` formatter, `hex_revert` nibble decoder, and round-trip tests. |
| `src/main.rs` | `clap` CLI (`-c`, `-g`, `-l`, `-s`, `-p`, `-r`) over files or stdin. |
| `tests/cli.rs` | Integration tests for `-p` encoding and `-r -p` decoding. |

---

## Design Decisions & Trade-Offs

- **Exact Chunk Reads (`read_full`):** Pipes often return short reads smaller than `cols` bytes; looping until a full row or EOF arrives prevents jagged mid-line breaks when dumping piped streams.
- **Printable ASCII Guard (`0x20..=0x7E`):** Non-printable control bytes and high bytes render as `.`, keeping terminal output safe when inspecting arbitrary binary executables.
- **Stream-Safe Seeking (`io::copy` to `io::sink`):** Skips `-s` bytes on non-seekable streams like stdin pipes just as cleanly as regular files.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Single linear pass over `N` bytes. |
| Space Complexity | `O(C)` | Row buffer proportional to column width (`16` bytes default). |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-xxd -l 64 binary.dat
printf "Hello" | ./target/release/cli-xxd -p | ./target/release/cli-xxd -r -p

make test && make lint
```

---

## Key Engineering Learnings

- **Bitwise Nibble Packing:** Decoding two ASCII hex digits into one byte via `(hi << 4) | lo` avoids heap allocations and string parsing overhead.
- **Round-Trip Property Tests:** Verifying `revert(dump(bytes)) == bytes` across control characters (`0x00`, `0xFF`, `\n`) catches column-alignment and padding bugs immediately.
