// Copyright 2026 The xxhash-rust-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes of one line of the test file, one hash after the other, lowest byte first. tests/oracle compiles this
// file too, against the Rust crate, so both programs make the same calls.

use crate::bytes;
use xxhash_rust::xxh3::{
    Xxh3, Xxh3Default, xxh3_128, xxh3_128_with_secret, xxh3_128_with_seed, xxh3_64, xxh3_64_with_secret,
    xxh3_64_with_seed,
};

pub fn results(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    // Seed 0 and seeds of one bit stand for themselves in a quarter of the cases.
    let seed = match seed % 8 {
        0 => 0,
        1 => 1 << (seed >> 58),
        _ => seed,
    };
    match kind {
        b'o' => whole(&data, seed),
        b'x' => secrets(&data, seed),
        _ => pieces(&data, &bytes::cuts(seed, len), seed),
    }
}

fn push64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push128(out: &mut Vec<u8>, value: u128) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// One message at once, with the default secret, and with a seed
fn whole(data: &[u8], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    push64(&mut out, xxh3_64(data));
    push64(&mut out, xxh3_64_with_seed(data, seed));
    push128(&mut out, xxh3_128(data));
    push128(&mut out, xxh3_128_with_seed(data, seed));
    out
}

/// Secrets of 136 to 256 bytes
fn secrets(data: &[u8], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let secret = bytes::bytes(2 + seed % 3, seed ^ 0x5bd1e9955bd1e995, 136 + (seed % 121) as usize);
    push64(&mut out, xxh3_64_with_secret(data, &secret));
    push128(&mut out, xxh3_128_with_secret(data, &secret));
    let secret = bytes::bytes(2, seed, 136);
    push64(&mut out, xxh3_64_with_secret(data, &secret));
    push128(&mut out, xxh3_128_with_secret(data, &secret));
    out
}

/// A secret of 192 bytes
fn secret192(seed: u64) -> [u8; 192] {
    let bytes = bytes::bytes(2, seed ^ 0x2545f4914f6cdd1d, 192);
    let mut secret = [0; 192];
    for i in 0..192 {
        secret[i] = bytes[i];
    }
    secret
}

/// The message in pieces, and then at once to the same hasher after `reset`
fn feed(out: &mut Vec<u8>, hasher: &mut Xxh3, data: &[u8], cuts: &[usize]) {
    let mut from = 0;
    for &to in cuts {
        hasher.update(&data[from..to]);
        from = to;
    }
    push64(out, hasher.digest());
    push128(out, hasher.digest128());
    hasher.reset();
    hasher.update(data);
    push64(out, hasher.digest());
}

/// The message in pieces, to each kind of hasher
fn pieces(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    feed(&mut out, &mut Xxh3::new(), data, cuts);
    feed(&mut out, &mut Xxh3::with_seed(seed), data, cuts);
    feed(&mut out, &mut Xxh3::with_secret(secret192(seed)), data, cuts);
    let mut hasher = Xxh3Default::new();
    let mut from = 0;
    for &to in cuts {
        hasher.update(&data[from..to]);
        from = to;
    }
    push64(&mut out, hasher.digest());
    push128(&mut out, hasher.digest128());
    hasher.reset();
    push64(&mut out, hasher.digest());
    out
}
