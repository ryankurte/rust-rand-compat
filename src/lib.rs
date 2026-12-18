//! A compatibility layer adapting generators between the traits of different
//! `rand_core` versions.
//!
//! | `rand_core` | feature          | infallible trait | fallible trait | crypto markers              |
//! |-------------|------------------|------------------|----------------|-----------------------------|
//! | 0.5         | `rand_core_0_5`  | `RngCore`        | (`RngCore::try_fill_bytes`) | `CryptoRng`    |
//! | 0.6         | `rand_core_0_6`  | `RngCore`        | (`RngCore::try_fill_bytes`) | `CryptoRng`    |
//! | 0.9         | `rand_core_0_9`  | `RngCore`        | `TryRngCore`   | `CryptoRng`, `TryCryptoRng` |
//! | 0.10        | `rand_core_0_10` | `Rng`            | `TryRng`       | `CryptoRng`, `TryCryptoRng` |
//!
//! Wrap a generator in the wrapper for *its own* `rand_core` version and the
//! result implements the traits of every other enabled version:
//!
//! - [`Wrap0_5`] for `rand_core` 0.5 generators (`rand` 0.7)
//! - [`Wrap0_6`] for `rand_core` 0.6 generators (`rand` 0.8)
//! - [`Wrap0_9`] for `rand_core` 0.9 generators (`rand` 0.9)
//! - [`Wrap0_10`] for `rand_core` 0.10 generators (`rand` 0.10)
//!
//! Every version implements its RNG trait for `&mut R`, so `Wrap0_6(&mut rng)`
//! adapts a borrowed generator.
//!
//! ## Fallibility
//!
//! `rand_core` 0.9 and 0.10 separate infallible (`RngCore` / `Rng`) and
//! fallible (`TryRngCore` / `TryRng`) traits. Legacy (0.5 / 0.6) generators
//! are adapted to the **fallible** traits so that `try_fill_bytes` failures
//! propagate as [`Error`] instead of being hidden. Where an infallible trait
//! is required, apply that version's `UnwrapErr` (`TryRngCore::unwrap_err`
//! in 0.9, `UnwrapErr(..)` in 0.10), which panics on failure.
//!
//! In the other direction 0.9 / 0.10 generators only need the fallible trait,
//! which every infallible generator also implements. The legacy
//! `next_u32` / `next_u64` / `fill_bytes` methods have no fallible variants,
//! so they panic if the wrapped generator fails, and the legacy
//! `try_fill_bytes` reports failures using the generic `Error::CUSTOM_START`
//! code.
//!
//! ## `rand_core` 0.6 generator used with `rand_core` 0.9 traits
//!
#![cfg_attr(
    not(all(feature = "std", feature = "rand_core_0_6", feature = "rand_core_0_9")),
    doc = "```ignore"
)]
#![cfg_attr(
    all(feature = "std", feature = "rand_core_0_6", feature = "rand_core_0_9"),
    doc = "```"
)]
//! use rand_0_8::rngs::OsRng;                                   // rand_core 0.6
//! use rand_core_0_9::{RngCore, CryptoRng, TryRngCore, TryCryptoRng};
//! use rand_compat::Wrap0_6;
//!
//! fn fallible<R: TryRngCore + TryCryptoRng>(r: &mut R) -> Result<u32, R::Error> {
//!     r.try_next_u32()
//! }
//!
//! fn infallible<R: RngCore + CryptoRng>(r: &mut R) -> u32 {
//!     r.next_u32()
//! }
//!
//! let a = fallible(&mut Wrap0_6(OsRng)).unwrap();
//! let b = infallible(&mut Wrap0_6(OsRng).unwrap_err());
//! ```
//!
//! ## `rand_core` 0.10 generator used with `rand_core` 0.6 traits
//!
#![cfg_attr(
    not(all(feature = "std", feature = "rand_core_0_6", feature = "rand_core_0_10")),
    doc = "```ignore"
)]
#![cfg_attr(
    all(feature = "std", feature = "rand_core_0_6", feature = "rand_core_0_10"),
    doc = "```"
)]
//! use rand_0_10::rngs::SysRng;                                 // rand_core 0.10
//! use rand_core_0_6::{RngCore, CryptoRng};
//! use rand_compat::Wrap0_10;
//!
//! fn something<R: RngCore + CryptoRng>(r: &mut R) -> u32 {
//!     r.next_u32()
//! }
//!
//! let n = something(&mut Wrap0_10(SysRng));
//! ```
//!
//! ## `rand_core` 0.9 generator used with `rand_core` 0.10 traits
//!
#![cfg_attr(
    not(all(feature = "std", feature = "rand_core_0_9", feature = "rand_core_0_10")),
    doc = "```ignore"
)]
#![cfg_attr(
    all(feature = "std", feature = "rand_core_0_9", feature = "rand_core_0_10"),
    doc = "```"
)]
//! use rand_0_9::rngs::OsRng;                                   // rand_core 0.9
//! use rand_core_0_10::{Rng, CryptoRng, UnwrapErr};
//! use rand_compat::Wrap0_9;
//!
//! fn something<R: Rng + CryptoRng>(r: &mut R) -> u32 {
//!     r.next_u32()
//! }
//!
//! let n = something(&mut UnwrapErr(Wrap0_9(OsRng)));
//! ```
//!
//! ## `rand_core` 0.5 generator used with `rand_core` 0.6 traits
//!
#![cfg_attr(
    not(all(feature = "std", feature = "rand_core_0_5", feature = "rand_core_0_6")),
    doc = "```ignore"
)]
#![cfg_attr(
    all(feature = "std", feature = "rand_core_0_5", feature = "rand_core_0_6"),
    doc = "```"
)]
//! use rand_0_7::rngs::OsRng;                                   // rand_core 0.5
//! use rand_core_0_6::{RngCore, CryptoRng};
//! use rand_compat::Wrap0_5;
//!
//! fn something<R: RngCore + CryptoRng>(r: &mut R) -> u32 {
//!     r.next_u32()
//! }
//!
//! let n = something(&mut Wrap0_5(OsRng));
//! ```

#![cfg_attr(not(feature = "std"), no_std)]
#![deny(missing_docs)]

/// Re-export of `rand_core` 0.5
#[cfg(feature = "rand_core_0_5")]
pub use rand_core_0_5;

/// Re-export of `rand_core` 0.6
#[cfg(feature = "rand_core_0_6")]
pub use rand_core_0_6;

/// Re-export of `rand_core` 0.9
#[cfg(feature = "rand_core_0_9")]
pub use rand_core_0_9;

/// Re-export of `rand_core` 0.10
#[cfg(feature = "rand_core_0_10")]
pub use rand_core_0_10;

#[macro_use]
mod macros;

#[cfg(any(feature = "rand_core_0_5", feature = "rand_core_0_6"))]
mod error;
#[cfg(any(feature = "rand_core_0_5", feature = "rand_core_0_6"))]
pub use error::Error;

#[cfg(feature = "rand_core_0_5")]
mod compat_0_5;
#[cfg(feature = "rand_core_0_5")]
pub use compat_0_5::Wrap0_5;

#[cfg(feature = "rand_core_0_6")]
mod compat_0_6;
#[cfg(feature = "rand_core_0_6")]
pub use compat_0_6::Wrap0_6;

#[cfg(feature = "rand_core_0_9")]
mod compat_0_9;
#[cfg(feature = "rand_core_0_9")]
pub use compat_0_9::Wrap0_9;

#[cfg(feature = "rand_core_0_10")]
mod compat_0_10;
#[cfg(feature = "rand_core_0_10")]
pub use compat_0_10::Wrap0_10;

#[cfg(test)]
mod tests;
