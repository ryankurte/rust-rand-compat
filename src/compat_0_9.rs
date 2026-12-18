//! Adapters for `rand_core` 0.9 generators.

/// Wrapper for `rand_core` 0.9 generators, implementing the RNG traits of
/// the other enabled `rand_core` versions.
///
/// The wrapped type only needs to implement the fallible
/// [`TryRngCore`](rand_core_0_9::TryRngCore); every infallible
/// [`RngCore`](rand_core_0_9::RngCore) does so via a blanket impl.
///
/// - `rand_core` 0.5: [`RngCore`](rand_core_0_5::RngCore) + [`CryptoRng`](rand_core_0_5::CryptoRng)
/// - `rand_core` 0.6: [`RngCore`](rand_core_0_6::RngCore) + [`CryptoRng`](rand_core_0_6::CryptoRng)
/// - `rand_core` 0.10: [`TryRng`](rand_core_0_10::TryRng) + [`TryCryptoRng`](rand_core_0_10::TryCryptoRng),
///   when the source error type implements [`core::error::Error`]
///
/// # Panics
///
/// `rand_core` 0.5 / 0.6 have no fallible variants of `next_u32`, `next_u64`
/// and `fill_bytes`, so these panic if the wrapped generator fails (the same
/// behaviour as `rand_core_0_9::UnwrapErr`). Their `try_fill_bytes` reports
/// failures with the generic `Error::CUSTOM_START` code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wrap0_9<T>(pub T);

impl<T> Wrap0_9<T> {
    /// Wrap a `rand_core` 0.9 generator
    pub const fn new(inner: T) -> Self {
        Self(inner)
    }

    /// Recover the wrapped generator
    pub fn into_inner(self) -> T {
        self.0
    }
}

#[cfg(feature = "rand_core_0_5")]
impl_legacy_from_modern!(
    Wrap0_9,
    rand_core_0_9::TryRngCore,
    TryCryptoRng,
    rand_core_0_5
);

#[cfg(feature = "rand_core_0_6")]
impl_legacy_from_modern!(
    Wrap0_9,
    rand_core_0_9::TryRngCore,
    TryCryptoRng,
    rand_core_0_6
);

/// `rand_core` 0.10 requires `core::error::Error` for the error type, which
/// 0.9 does not; the bound holds for every infallible 0.9 generator
/// (`Infallible`) and for `OsError` with `rand_core_0_9/std`.
#[cfg(feature = "rand_core_0_10")]
impl<T: rand_core_0_9::TryRngCore> rand_core_0_10::TryRng for Wrap0_9<T>
where
    T::Error: core::error::Error,
{
    type Error = T::Error;

    #[inline]
    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        self.0.try_next_u32()
    }

    #[inline]
    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        self.0.try_next_u64()
    }

    #[inline]
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        self.0.try_fill_bytes(dest)
    }
}

#[cfg(feature = "rand_core_0_10")]
impl<T: rand_core_0_9::TryRngCore + rand_core_0_9::TryCryptoRng> rand_core_0_10::TryCryptoRng
    for Wrap0_9<T>
where
    T::Error: core::error::Error,
{
}
