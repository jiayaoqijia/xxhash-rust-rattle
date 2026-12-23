# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The one-shot functions give the hash that the xxHash specification defines**, as
[`xxhash_rust/specs/Xxh3.antt`](xxhash_rust/specs/Xxh3.antt) writes it down: `xxh3_64`, `xxh3_64_with_seed`,
`xxh3_64_with_secret` and the same for `xxh3_128`. This holds for every input of whole bytes, every seed and every
secret of 136 bytes or more. The contracts are in [`xxhash_rust/src/oneshot.rt`](xxhash_rust/src/oneshot.rt).

**The streaming hashers `Xxh3` and `Xxh3Default` give the hash of all the pieces together**, for every way to cut them,
every order of calls, with clones and after `reset`. `update` is proved on what the hasher has seen so far, and `digest`
and `digest128` on that, for fewer than 2^64 bytes. Their words are in
[`xxhash_rust/specs/Stream.antt`](xxhash_rust/specs/Stream.antt), and the lemmas in
[`xxhash_rust/lemmas/Streams.antt`](xxhash_rust/lemmas/Streams.antt) prove that they are the one-shot hashes. The
contracts are in [`xxhash_rust/src/stream.rt`](xxhash_rust/src/stream.rt).

**The vector loop is the specification's loop.** `accumulate` and `scramble` work on eight lanes at once with `Simd`,
and are proved equal to the specification's steps on single lanes.

**The functions always end, and only a secret of fewer than 136 bytes makes one panic.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom, and the library has no `#[partial]` function.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is XXH3 a good hash? | Nothing is claimed. It isn't a cryptographic hash, and anyone can find inputs with the same hash |
| What does `digest` give after 2^64 bytes or more? | Nothing is claimed. The hasher counts the length modulo 2^64, as the crate does |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 12,981 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If `Xxh3.antt` copied the specification wrongly, the code would compute something else, and the
  proofs would hold. Against that, the proof checker computes fourteen published results from it, one on each path, in
  [`xxhash_rust/proofs/Checks.antt`](xxhash_rust/proofs/Checks.antt), and the vector test compares the code with the
  Rust crate and with 2,842 published results.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, the vector type `Simd`, and the contracts of the
  standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
