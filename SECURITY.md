# Security

XXH3 is a fast hash function for hash tables and checksums, and not a cryptographic one: anyone can find inputs with the
same hash, with or without a seed or a secret. Don't use it where an attacker chooses the input and a collision does
harm. The proofs say that the code computes XXH3 as its specification defines it, and nothing about how strong it is or
how long a call takes.

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

## Report a bug

Please report security bugs
[privately on GitHub](https://github.com/jiayaoqijia/xxhash-rust-rattle/security/advisories/new), and not in a public
issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or that the xxHash specification doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The proofs say nothing about time, memory use or timing attacks. The compiler behind Rattle, rustc, can add branches
  that the source lacks.
- Bytes of the input stay in memory after a value goes away.
- A program can end because it has no stack or heap left.
- Collisions of XXH3, and inputs chosen to make them.

For the Rust crate `xxhash-rust`, [RustSec](https://rustsec.org) lists no advisory (looked up on 2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
