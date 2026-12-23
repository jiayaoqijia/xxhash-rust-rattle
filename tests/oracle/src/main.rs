// Copyright 2026 The xxhash-rust-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `xxhash-rust` 0.8.21 gives.
//!
//! A line is `KIND PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. PATTERN, SEED and
//! LENGTH name the message and its pieces (`bytes.rs`). The kinds are:
//!
//! - `o`: one message at once, with the default secret and with a seed, in 64 and 128 bits
//! - `x`: the same with secrets of 136 to 256 bytes
//! - `p`: the message in pieces, to `Xxh3` made in each way and to `Xxh3Default`, and again after `reset`

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;
#[path = "../../vector_test/src/published.rs"]
mod published;

use std::io::Write;

fn main() {
    let (wrong, all) = published::check();
    println!("the crate on published results: {} of {} right", all - wrong, all);
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261223 };

    let mut lengths: Vec<usize> = (0..=2100).collect();
    lengths.extend([4095, 4096, 4097, 65_535, 65_536, 65_537, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..100 {
        lengths.push((2100 + random.next() % 200_000) as usize);
    }
    for len in lengths {
        for pattern in 0..5 {
            if len > 2100 || pattern == 2 || len % 5 == pattern as usize {
                for kind in [b'o', b'x', b'p'] {
                    let seed = random.next();
                    write!(out, "{} {pattern} {seed} {len} ", kind as char).unwrap();
                    for byte in cases::results(kind, pattern, seed, len) {
                        write!(out, "{byte:02x}").unwrap();
                    }
                    writeln!(out).unwrap();
                }
            }
        }
    }
}
