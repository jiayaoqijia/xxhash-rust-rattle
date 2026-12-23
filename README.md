<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">xxhash-rust-rattle</h1>

<p align="center">
  <strong>XXH3-64 and XXH3-128, proved equal to their definition in the xxHash specification</strong>
  <br />
  With the interface of <code>xxhash_rust::xxh3</code> in the Rust crate <a href="https://github.com/DoumanAsh/xxhash-rust"><code>xxhash-rust</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20xxhash--rust%200.8.21-12%2C981%20cases-blue" alt="tested against xxhash-rust 0.8.21: 12,981 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code. The interface may change without notice.

> [!IMPORTANT]
> - **Proved:** the one-shot functions, with a seed or a secret, and the streaming hashers give exactly the hash that the
>   xxHash specification defines, for every input and however it is cut into pieces. That covers the loop over `Simd`
>   vectors. Nothing panics but a secret that is too short, and every call ends.
> - **Not for security:** XXH3 finds accidents, not forgeries. Whoever wants two inputs with one hash can make them.
> - **Tested and not proved:** that the results are those of the Rust crate. The proofs compare with the xxHash
>   specification, and the tests with the crate and with the specification's published results.
> - **Missing:** XXH32 and XXH64, `SecretInput` and the `*_with_secret_input` functions, the builders, the traits
>   `Hasher` and `Default`, and `const_xxh3`, all of which the crate also has. [The rest](#what-is-missing).
> - **`digest` and `digest128` are proved for fewer than 2^64 bytes**, the limit of the length that the specification
>   mixes in. The proofs say nothing about time.

XXH3 is a fast hash function for hash tables, checksums and the like. It isn't a cryptographic hash. This library
computes its 64-bit and 128-bit forms, with a seed or a secret of your own, for an input at once or in pieces. Its
inner loop works on eight 64-bit lanes at a time, with Rattle's vector type `Simd`, and it is proved to compute the
specification's loop over single lanes.

```rust
use xxhash_rust::xxh3::{Xxh3, xxh3_128, xxh3_64, xxh3_64_with_seed};

assert!(xxh3_64(b"") == 0x2d06800538d394c2);
let at_once = xxh3_64_with_seed(b"hello world", 42);

let mut hasher = Xxh3::with_seed(42);
hasher.update(b"hello ");
hasher.update(b"world");
assert!(hasher.digest() == at_once);
let wide: u128 = xxh3_128(b"hello world");
```

| Claim | Basis |
|:--|:--|
| Each function gives the hash that the [xxHash specification](https://github.com/Cyan4973/xxHash/blob/dev/doc/xxhash_spec.md) defines, for every input, seed and secret of 136 bytes or more | **Proved** |
| A streaming hasher gives the hash of all its pieces together, for every way to cut them | **Proved**, for fewer than 2^64 bytes |
| The vector loop computes the specification's loop over single lanes | **Proved** |
| Nothing reads or writes memory that it shouldn't. Only a secret of fewer than 136 bytes makes a call panic | **Proved**, for every input |
| It gives the same results as the Rust crate in 12,981 cases, and 2,842 published results | **Tested** |
| For long inputs it is as fast as the Rust crate compiled with AVX2 | **Measured**, on one machine |
| It is hard to find two inputs with one hash | **No claim**, and it isn't |

**Related work.** [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs) also has XXH3 in Rattle, mostly as
tested code in Rattle's Rust dialect, with a smaller proved part about the lengths in the streaming buffer and the
place in the secret, and a model of streaming. There the value of the hash isn't proved against a specification.
[PraxisGrove/rattle-xxhash](https://github.com/PraxisGrove/rattle-xxhash) has XXH32 and XXH64. This library proves
XXH3's value for every path of the specification, one-shot and streaming. No code was taken from either.

## Features

- **The interface of `xxhash_rust::xxh3` in 0.8.21**: `xxh3_64`, `xxh3_64_with_seed`, `xxh3_64_with_secret`, the same
  for `xxh3_128`, the streaming hashers `Xxh3` and `Xxh3Default`, and the constants `DEFAULT_SECRET`,
  `DEFAULT_SECRET_SIZE` and `SECRET_SIZE_MIN`.
- **Proved from a definition** written from the specification document, with its names and in its order, which the
  proof checker also runs on published results.
- **A vector loop**: the stripes of 64 bytes go through eight lanes at once, with Rattle's `Simd`.
- **Lemmas for callers**, which turn a streamed hash into the one-shot one.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Bazelisk](https://bazel.build/install/bazelisk) installed as `bazel`,
and for the tests Rust with `cargo`. Rattle has no package manager and no binary release, so its compiler is built from
source first. That takes four to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and is done once.
Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/xxhash-rust-rattle.git
cd xxhash-rust-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/xxh3.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/xxh3.txt
```

The example prints:

```
checksum in two pieces: 11906ec51d1bb378
checksum at once:       11906ec51d1bb378
XXH3-64 of nothing:     2d06800538d394c2
XXH3-128 of "hello":    b5e9c1ad071b3e7fc779cfaa5e523818
```

and the vector test `published results: 2842 of 2842 right` and `vector_test: 12981 passed, 0 failed`. The first build
also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This library's own
proofs take about ten minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "xxhash_rust_rattle")
local_path_override(module_name = "xxhash_rust_rattle", path = "../xxhash-rust-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@xxhash_rust_rattle//xxhash_rust",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of XXH3 on numbers and lists of bytes, [`xxhash_rust/specs/Xxh3.antt`](xxhash_rust/specs/Xxh3.antt), written
from the [specification](https://github.com/Cyan4973/xxHash/blob/dev/doc/xxhash_spec.md), version 0.2.0, section by
section and with its names. These are its main parts:

```
h64_0to16 input secret seed = cond (eqb (length input) 0) (h64_empty secret seed)
    (cond (leb (length input) 3) (h64_1to3 input secret seed)
    (cond (leb (length input) 8) (h64_4to8 input secret seed) (h64_9to16 input secret seed)))

accumulate_lane input at secret offset i acc =
    let data = r64 input (at + 8 * i) in
    let key = bit_xor data (r64 secret (offset + 8 * i)) in
    let acc = set acc (bit_xor i 1) (add64 (get_or 0 acc (bit_xor i 1)) data) in
    set acc i (add64 (get_or 0 acc i) (mul64 (lower32 key) (higher32 key)))

h64_long input secret = final_merge (long_acc input secret) secret 11 (mul64 (length input) prime64_1)

xxh3_64_core input secret seed = cond (leb (length input) 16) (h64_0to16 input secret seed)
    (cond (leb (length input) 128) (h64_17to128 input secret seed)
    (cond (leb (length input) 240) (h64_129to240 input secret seed) (h64_long input secret)))
```

[`Checks.antt`](xxhash_rust/proofs/Checks.antt) tests this definition without any of the code. The proof checker
computes fourteen published results from it, in 64 and in 128 bits, for inputs of 0, 1, 6, 12, 100, 200 and 241 bytes:
one on each path of the definition.

```mermaid
flowchart LR
    src["<b>xxhash_rust/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>xxhash_rust/specs</b><br/>the specification as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>xxhash_rust/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a streaming hasher by its secret, its seed and the bytes that it has got: `holding secret seed seen`.
So every way to cut the input gives the same hash.

| Function | Promise |
|:--|:--|
| `xxh3_64`, `xxh3_128` | The specification's hash with the default secret and seed 0 |
| `xxh3_64_with_seed`, `xxh3_128_with_seed` | The hash with that seed: above 240 bytes with the secret that the seed gives |
| `xxh3_64_with_secret`, `xxh3_128_with_secret` | The hash with that secret, for 136 bytes or more. Fewer make them panic, and nothing else does |
| `Xxh3::new`, `Xxh3Default::new` | The hasher is `holding default_secret 0 []` |
| `Xxh3::with_seed` | It is `holding (derive_secret seed) seed []` |
| `Xxh3::with_secret` | It is `holding secret 0 []`, for a secret of 192 bytes |
| `update` | From `holding secret seed seen` it becomes `holding secret seed (seen ++ input)` |
| `reset` | It is `holding secret seed []` again |
| `digest`, `digest128` | From `holding secret seed seen` they give `stream_64 secret seed seen`, or `stream_128` |
| `Xxh3Default`'s `digest`, `digest128` | They give `xxh3_64 seen` and `xxh3_128 seen` |
| `clone` | The same hasher |

`stream_64` is what the specification's streaming form gives. The lemmas in
[`xxhash_rust/lemmas/Streams.antt`](xxhash_rust/lemmas/Streams.antt) say that it is the one-shot hash:
`digest-with_seed` that `stream_64 (derive_secret seed) seed seen ≡ xxh3_64_with_seed seen seed`, `digest-with_secret`
the same for a secret, and `digest-default` for neither, all with a 128-bit twin. The [example](example) uses one.

`digest` needs fewer than 2^64 bytes, since the specification mixes in the length as a 64-bit number and the hasher
counts modulo 2^64.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the specification, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 710 | 507 | 1,253 |

The short paths are straight-line code, and their proofs need little more than the tactic. The work is in two places.
The vector loop does in one step what the specification does lane by lane, so the proof takes a lane apart into the
words that it reads and shows that the eight lanes of `Simd` give the specification's list. The streaming hasher holds
up to 256 bytes and the 64 before them, since the last stripe of the specification may reach back into bytes that were
already hashed. Its proof shows that stripes hashed as they come, in pieces of any size, give the specification's
blocks, and that the last stripe is the one that the specification takes.

## Design

```mermaid
flowchart LR
    pieces["pieces of<br/>the input"] --> buf["<b>buffer</b><br/>up to 256 bytes"]
    pieces -- "whole runs of<br/>4 stripes" --> acc
    buf -- "when more comes" --> acc["<b>accumulate</b><br/>8 lanes at once"]
    acc -- "every 16 stripes" --> scr["<b>scramble</b>"]
    scr --> acc
    buf -- "at the end" --> last["<b>last stripe</b><br/>with the 64 bytes before"]
    last --> acc
    acc --> merge["<b>merge</b><br/>8 lanes into 64 or 128 bits"]
    short["240 bytes or fewer"] --> paths["<b>short paths</b><br/>0, 1-3, 4-8, 9-16,<br/>17-128, 129-240"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class buf,acc,scr,last step
    class merge,paths done
```

Inputs of up to 240 bytes take one of six short paths, which read the input and the secret at fixed places. Longer ones
go in stripes of 64 bytes through eight accumulators, and the accumulators are scrambled after each block. For the
default secret of 192 bytes, a block is 16 stripes. `accumulate` and `scramble` work on a `u64x8`, so one call is a few
vector instructions.

The streaming hasher keeps up to 256 bytes, which are 4 stripes, and hashes bytes beyond that straight from the caller's
slice. The last stripe always ends at the end of the input, so if fewer than 64 bytes are left it takes some from the
stripes before: the hasher keeps those 64 bytes too. Up to 240 bytes it hashes what it kept with the short paths.

## API

| Part | Available |
|:--|:--|
| One-shot functions | `xxh3_64`, `xxh3_64_with_seed`, `xxh3_64_with_secret`, `xxh3_128`, `xxh3_128_with_seed`, `xxh3_128_with_secret` |
| `Xxh3` | `new`, `with_seed`, `with_secret`, `update`, `digest`, `digest128`, `reset`, `Clone` |
| `Xxh3Default` | `new`, `update`, `digest`, `digest128`, `reset`, `Clone` |
| Constants | `DEFAULT_SECRET`, `DEFAULT_SECRET_SIZE`, `SECRET_SIZE_MIN` |

They are all in `xxhash_rust::xxh3`, as in the crate.

### What is missing

- XXH32 and XXH64, and the other modules of the crate.
  [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle) has those two.
- `SecretInput`, `xxh3_64_with_secret_input` and `xxh3_128_with_secret_input`.
- The builders `Xxh3Builder` and `Xxh3DefaultBuilder`, and the traits `Default`, `Hasher` and `BuildHasher`.
- `const_xxh3`, the same functions as `const fn`, which wasn't done here.
- A `no_std` build.

### What differs

Nothing that the tests found. Two things are worth knowing:

- `digest` and `digest128` are proved for fewer than 2^64 bytes only. Beyond that, both this library and the crate
  count the length modulo 2^64.
- A secret of fewer than 136 bytes makes the one-shot functions panic, as the crate's `assert` does.

## Use it with an AI model

[`skills/xxhash-rust-rattle`](skills/xxhash-rust-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/xxhash-rust-rattle
/plugin install xxhash-rust-rattle@xxhash-rust-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/xxhash-rust-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that hashes a file that arrives in pieces with XXH3, and prove that the result is that of the whole
> file.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`xxhash_rust/src`](xxhash_rust/src) | The code, with its contracts |
| [`xxhash_rust/specs`](xxhash_rust/specs) | The specification as a definition, and the words of the contracts |
| [`xxhash_rust/lemmas`](xxhash_rust/lemmas) | For callers: a streamed hash is the one-shot hash |
| [`xxhash_rust/proofs`](xxhash_rust/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 12,981 cases, and compares each with what the Rust crate 0.8.21 gives. A third hash an
input at once, in 64 and 128 bits, with the default secret and with a seed. A third do the same with random secrets of
136 to 256 bytes. A third feed it in up to eight random pieces to `Xxh3::new`, `with_seed`, `with_secret` and to
`Xxh3Default`, take both digests, reset, and hash it again in one piece. The lengths are all from 0 to 2,100, some
around 4 KiB, 64 KiB and 1 MiB, 3,000,001 and 100 random ones up to 200,000. The bytes are random, all 0, all 255, all
high or counting up. A quarter of the seeds are 0 or a single bit.

The same program checks 2,842 published results from the xxHash repository's
[`sanity_test_vectors.h`](https://github.com/Cyan4973/xxHash/blob/dev/tests/sanity_test_vectors.h): XXH3-64 and XXH3-128
for lengths up to 300, every 41st up to 4,160 and those above 4,150, each with the seeds there and with a secret of 147
bytes, and the seeded ones also streamed. The Rust crate passes the same check. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Thirty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and
each was refused, by an open goal or a failing proof:

- xxh3_64 uses seed 1
- xxh3_64_with_seed derives the long secret from another seed
- xxh3_64_with_secret panics for every secret
- xxh3_128 uses seed 1
- xxh3_128_with_seed uses the derived secret for short inputs
- xxh3_128_with_secret uses seed 1
- the empty input reads the wrong word of the secret
- 1 to 3 bytes: the first byte is shifted by 15
- 1 to 3 bytes, 128 bits: a rotation by 12
- 4 to 8 bytes: a rotation by 25
- 4 to 8 bytes, 128 bits: the length is shifted by 3
- 9 to 16 bytes: the last word is read a byte early
- 9 to 16 bytes, 128 bits: the length is shifted by 53
- 17 to 128 bytes: a wrong offset in the secret
- 129 to 240 bytes: the last step reads the secret at 120
- 129 to 240 bytes, 128 bits: the last step reads the secret at 104
- the vector loop takes the higher half of a key by a shift of 31
- the vector scramble shifts by 46
- the last stripe of a long input reads the secret a byte early
- the secret from a seed reads the wrong word of the default secret
- the streaming loop takes the secret's offset from the wrong counter
- a streaming digest uses its own secret where the specification takes the default one
- `update` does nothing
- `update` drops the first byte after a piece boundary
- `update` keeps half of a short piece
- `digest128` reads the secret a byte early
- the last stripe copies the wrong bytes from before the buffer
- `reset` keeps the count of stripes
- `Xxh3::with_seed` keeps the default secret
- `Xxh3::with_secret` ignores the secret
- `Xxh3::new` uses seed 1
- a clone forgets the buffer
- `Xxh3Default::new` uses seed 1
- `Xxh3Default::update` adds the piece twice
- `Xxh3Default::reset` does nothing
- `Xxh3Default::digest` flips a bit
- `Xxh3Default::digest128` gives the 64-bit hash

Some proofs name the steps of the code, so a change that renames a step is refused for that reason alone. Four such
refusals were not counted, and other bugs in the same places took their part.

</details>

## Benchmarks

The lower the better: the time of one call. `Rust` is `xxhash-rust` 0.8.21, compiled by rustc 1.97 with LTO. Rattle
always uses AVX2, and the last column lets Rust do that too. The input is all sevens.

| What | Size | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| `xxh3_64` | 16 B | 4.1 ns | 4.9 ns | 5.2 ns |
| `xxh3_64` | 128 B | 15.2 ns | 13.5 ns | 13.8 ns |
| `xxh3_64` | 1 KiB | 53.1 ns | 68.3 ns | 46.3 ns |
| `xxh3_64` | 64 KiB | 2,810 ns | 4,010 ns | 2,739 ns |
| `xxh3_64` | 1 MiB | 46.9 µs | 65.6 µs | 46.4 µs |
| `xxh3_64_with_seed` | 16 B | 5.2 ns | 4.5 ns | 4.5 ns |
| `xxh3_64_with_seed` | 128 B | 17.5 ns | 15.0 ns | 13.1 ns |
| `xxh3_64_with_seed` | 1 KiB | 66.6 ns | 82.5 ns | 56.4 ns |
| `xxh3_64_with_seed` | 64 KiB | 2,798 ns | 4,015 ns | 2,727 ns |
| `xxh3_64_with_seed` | 1 MiB | 46.8 µs | 65.5 µs | 46.4 µs |
| `xxh3_128` | 16 B | 7.4 ns | 6.3 ns | 6.7 ns |
| `xxh3_128` | 128 B | 19.2 ns | 17.2 ns | 17.0 ns |
| `xxh3_128` | 1 KiB | 61.9 ns | 74.7 ns | 47.5 ns |
| `xxh3_128` | 64 KiB | 2,809 ns | 4,016 ns | 2,789 ns |
| `xxh3_128` | 1 MiB | 47.5 µs | 65.6 µs | 46.5 µs |
| `Xxh3`: `new`, 4 `update`s, `digest` | 16 B | 49.2 ns | 47.5 ns | 43.5 ns |
| `Xxh3`: `new`, 4 `update`s, `digest` | 128 B | 50.3 ns | 47.7 ns | 44.7 ns |
| `Xxh3`: `new`, 4 `update`s, `digest` | 1 KiB | 106 ns | 135 ns | 91.2 ns |
| `Xxh3`: `new`, 4 `update`s, `digest` | 64 KiB | 2,225 ns | 4,823 ns | 2,639 ns |
| `Xxh3`: `new`, 4 `update`s, `digest` | 1 MiB | 37.3 µs | 77.6 µs | 43.1 µs |

For long inputs this library and the crate with AVX2 hash about 22 GB/s, and the crate without it about 16 GB/s. The
streaming hasher here was faster than the crate's for long inputs. For short inputs the three are within a few
nanoseconds of each other, either way.

These are the best of 27 runs (3 times 9) on a shared cloud machine that others used at the same time, so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### XXH3 or XXH64?

Whichever your format asks for. They give different hashes. XXH3 is the newer one, and faster on most inputs. This
library has XXH3 only.

### Is the 64-bit hash the lower half of the 128-bit one?

For inputs of 1 to 3 bytes and above 240 bytes, the lower 64 bits of XXH3-128 are XXH3-64. For the others they aren't,
since the two read other parts of the secret.

### Is it a cryptographic hash?

No. Anyone can make inputs with the same hash, also with a seed. Use it for hash tables, checksums against accidents
and the like.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `xxhash-rust` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //xxhash_rust:xxhash_rust.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code, and nothing here says how long a call takes. If you think that you have found a security
bug, please report it [privately](https://github.com/jiayaoqijia/xxhash-rust-rattle/security/advisories/new), and not
in a public issue. [SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong
thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

xxhash-rust-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

XXH3 and its specification are by Yann Collet. The interface follows
[`xxhash-rust`](https://github.com/DoumanAsh/xxhash-rust) by Douman, which is under the Boost Software License 1.0.
Neither has a part in this library. The code is new, written from the specification. A copy routine and two lemmas
come from [twox-hash-rattle](https://github.com/jiayaoqijia/twox-hash-rattle) by the same author.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
