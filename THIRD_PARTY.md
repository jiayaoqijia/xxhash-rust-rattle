# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The xxHash specification

By Yann Collet. [`xxhash_spec.md`](https://github.com/Cyan4973/xxHash/blob/dev/doc/xxhash_spec.md), version 0.2.0, may
be copied and distributed under [its notice](licenses/xxhash/NOTICE). `xxhash_rust/specs/Xxh3.antt` writes down its
definition of XXH3 in AnTT. None of its text and no code of the xxHash library is here, whose license is BSD-2-Clause.

`tests/vector_test/src/published.rs` has a part of the published results in
[`tests/sanity_test_vectors.h`](https://github.com/Cyan4973/xxHash/blob/dev/tests/sanity_test_vectors.h) of the xxHash
repository (BSD-2-Clause): 2,842 of its XXH3 results, and its way to make the test input.

## The Rust crate `xxhash-rust`

By Douman, under the [Boost Software License 1.0](licenses/xxhash-rust/LICENSE).

| Files | Follow |
|:--|:--|
| `xxhash_rust/src/xxh3.rt`, `oneshot.rt`, `stream.rt`, `secret.rt` | The names and signatures of `xxhash_rust::xxh3` in version 0.8.21, and the layout of its streaming state: a buffer of 256 bytes, the count of stripes, the total length |
| `xxhash_rust/src/secret.rt` | The default secret of 192 bytes, which is also in the specification |

The code is new: it was written from the specification, and its loops follow the specification's steps. `tests/oracle`
and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## twox-hash-rattle

By the same author, under the GNU General Public License, version 3. The function `put` in `xxhash_rust/src/secret.rt`
and the lemmas `put_by` in `xxhash_rust/proofs/Copies.antt` and `pasted-front` in `xxhash_rust/proofs/Secret.antt` come
from [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle/tree/5a97e59291ed872cb72e01a6757ee11758f5b83c)
at commit `5a97e59291ed872cb72e01a6757ee11758f5b83c`, and have its copyright line.

## blake2-rattle

By the same author, under the GNU General Public License, version 3. The layout of this repository, the tests against
the Rust crate and the benchmarks are adapted from [blake2-rattle](https://github.com/jiayaoqijia/blake2-rattle).

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
