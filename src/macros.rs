//! Private macros generating the repetitive cross-version trait impls.
//!
//! Every macro takes the wrapper type and the source / destination `rand_core`
//! crate names. Feature gates are applied at the invocation site.

/// Resolve a legacy error code, falling back to the generic custom code
/// when the source error carries none.
#[cfg(any(feature = "rand_core_0_5", feature = "rand_core_0_6"))]
#[allow(dead_code)] // unused when only one legacy version is enabled
pub(crate) fn legacy_code(
    code: Option<core::num::NonZeroU32>,
    custom_start: u32,
) -> core::num::NonZeroU32 {
    code.unwrap_or_else(|| {
        core::num::NonZeroU32::new(custom_start).expect("CUSTOM_START is non-zero")
    })
}

/// Implement a legacy (0.5 / 0.6) `RngCore` + `CryptoRng` for a wrapper
/// around another legacy generator. Error codes are forwarded where present.
#[allow(unused_macros)]
macro_rules! impl_legacy_from_legacy {
    ($wrapper:ident, $src:ident, $dst:ident) => {
        impl<T: $src::RngCore> $dst::RngCore for $wrapper<T> {
            #[inline]
            fn next_u32(&mut self) -> u32 {
                self.0.next_u32()
            }

            #[inline]
            fn next_u64(&mut self) -> u64 {
                self.0.next_u64()
            }

            #[inline]
            fn fill_bytes(&mut self, dest: &mut [u8]) {
                self.0.fill_bytes(dest)
            }

            fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), $dst::Error> {
                self.0.try_fill_bytes(dest).map_err(|e| {
                    $dst::Error::from($crate::macros::legacy_code(
                        e.code(),
                        $dst::Error::CUSTOM_START,
                    ))
                })
            }
        }

        impl<T: $src::RngCore + $src::CryptoRng> $dst::CryptoRng for $wrapper<T> {}
    };
}

/// Implement a legacy (0.5 / 0.6) `RngCore` + `CryptoRng` for a wrapper
/// around a modern fallible generator (0.9 `TryRngCore` / 0.10 `TryRng`).
///
/// The legacy infallible methods panic on failure (as `UnwrapErr` does);
/// `try_fill_bytes` maps any failure to the generic custom error code.
#[allow(unused_macros)]
macro_rules! impl_legacy_from_modern {
    ($wrapper:ident, $src:ident :: $src_trait:ident, $src_crypto:ident, $dst:ident) => {
        impl<T: $src::$src_trait> $dst::RngCore for $wrapper<T> {
            #[inline]
            fn next_u32(&mut self) -> u32 {
                self.0.try_next_u32().unwrap_or_else(|e| {
                    panic!(
                        "rand_compat: {}: next_u32 failed: {}",
                        stringify!($wrapper),
                        e
                    )
                })
            }

            #[inline]
            fn next_u64(&mut self) -> u64 {
                self.0.try_next_u64().unwrap_or_else(|e| {
                    panic!(
                        "rand_compat: {}: next_u64 failed: {}",
                        stringify!($wrapper),
                        e
                    )
                })
            }

            #[inline]
            fn fill_bytes(&mut self, dest: &mut [u8]) {
                self.0.try_fill_bytes(dest).unwrap_or_else(|e| {
                    panic!(
                        "rand_compat: {}: fill_bytes failed: {}",
                        stringify!($wrapper),
                        e
                    )
                })
            }

            fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), $dst::Error> {
                self.0.try_fill_bytes(dest).map_err(|_| {
                    $dst::Error::from($crate::macros::legacy_code(None, $dst::Error::CUSTOM_START))
                })
            }
        }

        impl<T: $src::$src_trait + $src::$src_crypto> $dst::CryptoRng for $wrapper<T> {}
    };
}

/// Implement a modern fallible trait (0.9 `TryRngCore` / 0.10 `TryRng`) and
/// its crypto marker for a wrapper around a legacy (0.5 / 0.6) generator.
///
/// All methods are routed through the legacy `try_fill_bytes` so that
/// failures propagate as [`crate::Error`] instead of panicking.
#[allow(unused_macros)]
macro_rules! impl_modern_from_legacy {
    ($wrapper:ident, $src:ident, $variant:ident, $dst:ident :: $dst_trait:ident, $dst_crypto:ident) => {
        impl<T: $src::RngCore> $dst::$dst_trait for $wrapper<T> {
            type Error = $crate::Error;

            fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
                let mut buf = [0u8; 4];
                self.0
                    .try_fill_bytes(&mut buf)
                    .map_err($crate::Error::$variant)?;
                Ok(u32::from_le_bytes(buf))
            }

            fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
                let mut buf = [0u8; 8];
                self.0
                    .try_fill_bytes(&mut buf)
                    .map_err($crate::Error::$variant)?;
                Ok(u64::from_le_bytes(buf))
            }

            fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
                self.0.try_fill_bytes(dest).map_err($crate::Error::$variant)
            }
        }

        impl<T: $src::RngCore + $src::CryptoRng> $dst::$dst_crypto for $wrapper<T> {}
    };
}
