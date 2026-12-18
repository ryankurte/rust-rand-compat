# rand_compat

A compatibility layer for adapting generators between the `rand_core` traits of different versions, see the [docs](https://docs.rs/rand-compat) for usage details.

## Status

[![GitHub tag](https://img.shields.io/github/tag/ryankurte/rust-rand-compat.svg)](https://github.com/ryankurte/rust-rand-compat)
[![Build Status](https://github.com/ryankurte/rust-rand-compat/actions/workflows/rust.yml/badge.svg)](https://github.com/ryankurte/rust-rand-compat/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/rand-compat.svg)](https://crates.io/crates/rand-compat)
[![Docs.rs](https://docs.rs/rand-compat/badge.svg)](https://docs.rs/rand-compat)

## Usage

Wrap a generator in the wrapper for *its own* `rand_core` version, and the result implements the RNG and `CryptoRng` traits of every other enabled version.

| `rand_core` | `rand` | wrapper    | feature          | adapted to in other versions                   |
|-------------|--------|------------|------------------|------------------------------------------------|
| 0.5         | 0.7    | `Wrap0_5`  | `rand_core_0_5`  | 0.6 `RngCore`, 0.9 `TryRngCore`, 0.10 `TryRng` |
| 0.6         | 0.8    | `Wrap0_6`  | `rand_core_0_6`  | 0.5 `RngCore`, 0.9 `TryRngCore`, 0.10 `TryRng` |
| 0.9         | 0.9    | `Wrap0_9`  | `rand_core_0_9`  | 0.5 / 0.6 `RngCore`, 0.10 `TryRng`             |
| 0.10        | 0.10   | `Wrap0_10` | `rand_core_0_10` | 0.5 / 0.6 `RngCore`, 0.9 `TryRngCore`          |

All version features are enabled by default; disable `default-features` and pick the versions you need to trim the dependency tree. The crate is `no_std` unless the `std` feature is enabled.

```rust
use rand_0_8::rngs::OsRng;                      // a rand_core 0.6 generator
use rand_core_0_9::{RngCore, CryptoRng, TryRngCore};
use rand_compat::Wrap0_6;

fn something<R: RngCore + CryptoRng>(r: &mut R) -> u32 {
    r.next_u32()
}

// Legacy generators are adapted to the *fallible* 0.9 / 0.10 traits so that
// `try_fill_bytes` failures propagate; use `unwrap_err()` / `UnwrapErr` for
// the infallible traits.
let n = something(&mut Wrap0_6(OsRng).unwrap_err());
```

Minimum supported Rust version: 1.85 (required by `rand_core` 0.10).
