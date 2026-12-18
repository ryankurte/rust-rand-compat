//! Error type for adapting legacy (`rand_core` 0.5 / 0.6) generators to the
//! fallible traits of newer `rand_core` versions.

use core::num::NonZeroU32;

/// Error returned when a wrapped `rand_core` 0.5 / 0.6 generator fails.
///
/// `rand_core` 0.9 / 0.10 fallible traits require an error type implementing
/// `Display` (0.9) or [`core::error::Error`] (0.10). The legacy `rand_core`
/// error types only implement `std::error::Error` with their `std` feature,
/// so this type wraps them to provide those impls unconditionally.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Error from a `rand_core` 0.5 generator
    #[cfg(feature = "rand_core_0_5")]
    #[error("rand_core 0.5: {0}")]
    RandCore0_5(rand_core_0_5::Error),

    /// Error from a `rand_core` 0.6 generator
    #[cfg(feature = "rand_core_0_6")]
    #[error("rand_core 0.6: {0}")]
    RandCore0_6(rand_core_0_6::Error),
}

impl Error {
    /// Fetch the underlying error code, if one is available.
    ///
    /// See [`rand_core_0_6::Error::code`] for the meaning of the code ranges.
    pub fn code(&self) -> Option<NonZeroU32> {
        match self {
            #[cfg(feature = "rand_core_0_5")]
            Error::RandCore0_5(e) => e.code(),
            #[cfg(feature = "rand_core_0_6")]
            Error::RandCore0_6(e) => e.code(),
        }
    }
}

#[cfg(feature = "rand_core_0_5")]
impl From<rand_core_0_5::Error> for Error {
    fn from(e: rand_core_0_5::Error) -> Self {
        Error::RandCore0_5(e)
    }
}

#[cfg(feature = "rand_core_0_6")]
impl From<rand_core_0_6::Error> for Error {
    fn from(e: rand_core_0_6::Error) -> Self {
        Error::RandCore0_6(e)
    }
}
