//! Adapters for `rand_core` 0.6 generators.

/// Wrapper for `rand_core` 0.6 generators, implementing the RNG traits of
/// the other enabled `rand_core` versions.
///
/// - `rand_core` 0.5: [`RngCore`](rand_core_0_5::RngCore) + [`CryptoRng`](rand_core_0_5::CryptoRng)
/// - `rand_core` 0.9: [`TryRngCore`](rand_core_0_9::TryRngCore) + [`TryCryptoRng`](rand_core_0_9::TryCryptoRng)
/// - `rand_core` 0.10: [`TryRng`](rand_core_0_10::TryRng) + [`TryCryptoRng`](rand_core_0_10::TryCryptoRng)
///
/// For the newer versions the *fallible* traits are implemented so that
/// `try_fill_bytes` failures propagate as [`Error`](crate::Error). Where an
/// infallible generator is required, wrap again with that version's
/// `UnwrapErr` (`rand_core_0_9::TryRngCore::unwrap_err` / `rand_core_0_10::UnwrapErr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wrap0_6<T>(pub T);

impl<T> Wrap0_6<T> {
    /// Wrap a `rand_core` 0.6 generator
    pub const fn new(inner: T) -> Self {
        Self(inner)
    }

    /// Recover the wrapped generator
    pub fn into_inner(self) -> T {
        self.0
    }
}

#[cfg(feature = "rand_core_0_5")]
impl_legacy_from_legacy!(Wrap0_6, rand_core_0_6, rand_core_0_5);

#[cfg(feature = "rand_core_0_9")]
impl_modern_from_legacy!(
    Wrap0_6,
    rand_core_0_6,
    RandCore0_6,
    rand_core_0_9::TryRngCore,
    TryCryptoRng
);

#[cfg(feature = "rand_core_0_10")]
impl_modern_from_legacy!(
    Wrap0_6,
    rand_core_0_6,
    RandCore0_6,
    rand_core_0_10::TryRng,
    TryCryptoRng
);
