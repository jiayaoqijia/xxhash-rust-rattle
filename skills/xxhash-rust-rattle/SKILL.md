---
name: xxhash-rust-rattle
description: "Use xxhash-rust-rattle, the hash functions XXH3-64 and XXH3-128 (the crate xxhash-rust 0.8.21) with proofs for Rattle. Use when Rattle code (.rt files) uses `xxhash_rust::xxh3`, `xxh3_64`, `xxh3_128` or `Xxh3`, needs a fast non-cryptographic hash or checksum, when porting Rust code that uses the `xxhash-rust` crate, or when a proof has to say what such a hash is."
license: GPL-3.0-only
---

# xxhash-rust-rattle

XXH3-64 and XXH3-128 with the interface of `xxhash_rust::xxh3` in the Rust crate `xxhash-rust` 0.8.21. Its contracts are
proved from the xxHash specification, so your proofs can build on them.

**Know what is missing:** XXH32, XXH64, `SecretInput` and the `*_with_secret_input` functions, the builders, the
`Hasher` and `Default` traits, `const_xxh3`. XXH3 is not a cryptographic hash: anyone can find inputs with the same
hash. The proofs say nothing about timing.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `xxhash-rust-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/xxhash-rust-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "xxhash_rust_rattle")
   local_path_override(module_name = "xxhash_rust_rattle", path = "../xxhash-rust-rattle")
   ```

3. Add `"@xxhash_rust_rattle//xxhash_rust"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build checks it.

## Call it

```rattle
use xxhash_rust::xxh3::{Xxh3, xxh3_128, xxh3_64, xxh3_64_with_secret, xxh3_64_with_seed};

let a: u64 = xxh3_64(b"hello");
let b: u64 = xxh3_64_with_seed(b"hello", 42);
let c: u128 = xxh3_128(b"hello");
let d: u64 = xxh3_64_with_secret(b"hello", &secret);   // panics if the secret has fewer than 136 bytes

let mut hasher = Xxh3::with_seed(42);   // or Xxh3::new(), Xxh3::with_secret([u8; 192]), Xxh3Default::new()
hasher.update(b"hel");
hasher.update(b"lo");
assert!(hasher.digest() == b);          // digest128() for 128 bits; reset() starts again
```

- **How the input is cut doesn't matter**, only its bytes.
- `Xxh3::with_secret` takes exactly 192 bytes, as in the crate; the one-shot functions take 136 or more.

## Prove with it

`Rattle.xxhash_rust.specs` has the words:

| Word | Meaning |
|:--|:--|
| `xxh3_64 input`, `xxh3_64_with_seed input seed`, `xxh3_64_with_secret input secret` | The 64-bit hash, as the specification defines it |
| `xxh3_128 …`, with the same forms | The 128-bit hash, as `low + 2 ^ 64 * high` |
| `derive_secret seed` | The secret that a seed gives |
| `holding secret seed seen` | A streaming hasher with that secret and seed, after the bytes `seen`, however they came |
| `stream_64 secret seed seen`, `stream_128 …` | What `digest` and `digest128` give |

| After | The fact is |
|:--|:--|
| `xxh3_64(input)` and the other one-shot functions | `result ≡ xxh3_64 input.now`, and so on |
| `Xxh3::new()`, `Xxh3Default::new()` | The hasher is `holding default_secret 0 []` |
| `Xxh3::with_seed(seed)` | It is `holding (derive_secret seed) seed []` |
| `Xxh3::with_secret(secret)` | It is `holding secret 0 []` |
| `hasher.update(bytes)` | If it was `holding secret seed seen`, it is `holding secret seed (seen ++ bytes.now)` |
| `hasher.reset()` | It is `holding secret seed []` again |
| `hasher.digest()` | If it is `holding secret seed seen`, `result ≡ stream_64 secret seed seen`, for fewer than 2^64 bytes |
| `Xxh3Default`'s `digest()` | `result ≡ xxh3_64 seen` directly |

`Rattle.xxhash_rust.specs.Lemmas.Streams` turns `stream_64` into the one-shot words: `digest-with_seed`,
`digest-with_secret` and `digest-default`, and the same with `digest128-`. The example uses `digest-with_seed` to prove
that a hash in two pieces is `xxh3_64_with_seed (first ++ second) seed`:

```antt
from Rattle.xxhash_rust.specs.Lemmas.Streams use digest-with_seed

-- … the hasher's facts, then:
    known.digest.ensures.value secret seen seed held small ∙ digest-with_seed seed seen
```

Nothing here gives `a ≡ b` from equal hashes, and no proof can.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
