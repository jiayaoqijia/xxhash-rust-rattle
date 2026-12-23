// Copyright 2026 The blake2-rattle Authors
// Copyright 2026 The xxhash-rust-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hash functions. This file also compiles against the Rust crate `xxhash-rust`, with which it compares: see
// README.md.

use std::hint::black_box;
use std::time::Instant;
use xxhash_rust::xxh3::{Xxh3, xxh3_128, xxh3_64, xxh3_64_with_seed};

fn line(name: &str, best: u64, rounds: u64, bytes: u64) {
    let hundredths = best * 100 / rounds;
    let speed = if best == 0 { 0 } else { bytes * rounds * 1000 / best };
    println!("{:<34} {:>10}.{:02} ns {:>8} MB/s", name, hundredths / 100, hundredths % 100, speed);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $bytes:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds, $bytes as u64);
    }};
}

// Sizes, with the number of calls for each run
const SIZES: [(usize, u64); 5] = [(16, 2_000_000), (128, 1_000_000), (1024, 200_000), (65536, 4_000), (1_048_576, 200)];

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);
    let names = ["    16 B", "    128 B", "    1 KiB", "    64 KiB", "    1 MiB"];
    println!("xxh3_64");
    for i in 0..5 {
        let (len, rounds) = SIZES[i];
        time!(names[i], rounds, len, {
            black_box(xxh3_64(black_box(&data[..len])));
        });
    }
    println!("xxh3_64_with_seed");
    for i in 0..5 {
        let (len, rounds) = SIZES[i];
        time!(names[i], rounds, len, {
            black_box(xxh3_64_with_seed(black_box(&data[..len]), black_box(42)));
        });
    }
    println!("xxh3_128");
    for i in 0..5 {
        let (len, rounds) = SIZES[i];
        time!(names[i], rounds, len, {
            black_box(xxh3_128(black_box(&data[..len])));
        });
    }
    println!("Xxh3: new, 4 updates, digest");
    for i in 0..5 {
        let (len, rounds) = SIZES[i];
        let piece = len / 4;
        time!(names[i], rounds, len, {
            let mut hasher = Xxh3::new();
            hasher.update(black_box(&data[..piece]));
            hasher.update(black_box(&data[piece..2 * piece]));
            hasher.update(black_box(&data[2 * piece..3 * piece]));
            hasher.update(black_box(&data[3 * piece..len]));
            black_box(hasher.digest());
        });
    }
}
