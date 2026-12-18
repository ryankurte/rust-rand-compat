//! Cross-version adaptation tests.
//!
//! `Counter` generators yield a predictable byte / word sequence natively in
//! each `rand_core` version; `Failing` generators always fail. Consumer
//! functions are bounded on the target version's RNG *and* crypto traits so
//! marker propagation is checked at compile time.

#![allow(dead_code)]

#[cfg(any(feature = "rand_core_0_5", feature = "rand_core_0_6"))]
use core::num::NonZeroU32;

/// Shared counter state: every byte or word consumed increments the counter
#[derive(Default)]
struct State(u64);

impl State {
    fn word(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
    fn fill(&mut self, dest: &mut [u8]) {
        for b in dest {
            *b = self.word() as u8;
        }
    }
}

/// Output of a consumer: `next_u32`, `next_u64`, then a 4-byte fill
type Out = (u32, u64, [u8; 4]);

/// Expected output when words are delegated directly
const DIRECT: Out = (1, 2, [3, 4, 5, 6]);
/// Expected output when words are derived from `try_fill_bytes` (legacy -> modern)
const VIA_FILL: Out = (0x0403_0201, 0x0c0b_0a09_0807_0605, [13, 14, 15, 16]);

/// A fixed legacy error code for the failing generators
const CODE: u32 = 0xC000_0042;

#[derive(Debug)]
pub struct Fail;
impl core::fmt::Display for Fail {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("fail")
    }
}
impl core::error::Error for Fail {}

// ---- rand_core 0.5 ---------------------------------------------------------

#[cfg(feature = "rand_core_0_5")]
mod v5 {
    use super::*;
    use rand_core_0_5::{CryptoRng, Error, RngCore};

    #[derive(Default)]
    pub struct Counter(pub State);
    impl RngCore for Counter {
        fn next_u32(&mut self) -> u32 {
            self.0.word() as u32
        }
        fn next_u64(&mut self) -> u64 {
            self.0.word()
        }
        fn fill_bytes(&mut self, dest: &mut [u8]) {
            self.0.fill(dest)
        }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Error> {
            self.0.fill(dest);
            Ok(())
        }
    }
    impl CryptoRng for Counter {}

    pub struct Failing;
    impl RngCore for Failing {
        fn next_u32(&mut self) -> u32 {
            panic!("fail")
        }
        fn next_u64(&mut self) -> u64 {
            panic!("fail")
        }
        fn fill_bytes(&mut self, _: &mut [u8]) {
            panic!("fail")
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Error> {
            Err(Error::from(NonZeroU32::new(CODE).unwrap()))
        }
    }
    impl CryptoRng for Failing {}

    pub fn consume<R: RngCore + CryptoRng>(r: &mut R) -> Out {
        let mut buf = [0u8; 4];
        let a = r.next_u32();
        let b = r.next_u64();
        r.fill_bytes(&mut buf);
        (a, b, buf)
    }

    pub fn try_fill<R: RngCore>(r: &mut R) -> Result<(), Error> {
        r.try_fill_bytes(&mut [0u8; 4])
    }
}

// ---- rand_core 0.6 ---------------------------------------------------------

#[cfg(feature = "rand_core_0_6")]
mod v6 {
    use super::*;
    use rand_core_0_6::{CryptoRng, Error, RngCore};

    #[derive(Default)]
    pub struct Counter(pub State);
    impl RngCore for Counter {
        fn next_u32(&mut self) -> u32 {
            self.0.word() as u32
        }
        fn next_u64(&mut self) -> u64 {
            self.0.word()
        }
        fn fill_bytes(&mut self, dest: &mut [u8]) {
            self.0.fill(dest)
        }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Error> {
            self.0.fill(dest);
            Ok(())
        }
    }
    impl CryptoRng for Counter {}

    pub struct Failing;
    impl RngCore for Failing {
        fn next_u32(&mut self) -> u32 {
            panic!("fail")
        }
        fn next_u64(&mut self) -> u64 {
            panic!("fail")
        }
        fn fill_bytes(&mut self, _: &mut [u8]) {
            panic!("fail")
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Error> {
            Err(Error::from(NonZeroU32::new(CODE).unwrap()))
        }
    }
    impl CryptoRng for Failing {}

    pub fn consume<R: RngCore + CryptoRng>(r: &mut R) -> Out {
        let mut buf = [0u8; 4];
        let a = r.next_u32();
        let b = r.next_u64();
        r.fill_bytes(&mut buf);
        (a, b, buf)
    }

    pub fn try_fill<R: RngCore>(r: &mut R) -> Result<(), Error> {
        r.try_fill_bytes(&mut [0u8; 4])
    }
}

// ---- rand_core 0.9 ---------------------------------------------------------

#[cfg(feature = "rand_core_0_9")]
mod v9 {
    use super::*;
    use rand_core_0_9::{CryptoRng, RngCore, TryCryptoRng, TryRngCore};

    #[derive(Default)]
    pub struct Counter(pub State);
    impl RngCore for Counter {
        fn next_u32(&mut self) -> u32 {
            self.0.word() as u32
        }
        fn next_u64(&mut self) -> u64 {
            self.0.word()
        }
        fn fill_bytes(&mut self, dest: &mut [u8]) {
            self.0.fill(dest)
        }
    }
    impl CryptoRng for Counter {}

    pub struct Failing;
    impl TryRngCore for Failing {
        type Error = Fail;
        fn try_next_u32(&mut self) -> Result<u32, Fail> {
            Err(Fail)
        }
        fn try_next_u64(&mut self) -> Result<u64, Fail> {
            Err(Fail)
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Fail> {
            Err(Fail)
        }
    }
    impl TryCryptoRng for Failing {}

    /// Consume via the fallible traits
    pub fn consume<R: TryRngCore + TryCryptoRng>(r: &mut R) -> Result<Out, R::Error> {
        let mut buf = [0u8; 4];
        let a = r.try_next_u32()?;
        let b = r.try_next_u64()?;
        r.try_fill_bytes(&mut buf)?;
        Ok((a, b, buf))
    }

    /// Consume via the infallible traits
    pub fn consume_infallible<R: RngCore + CryptoRng>(r: &mut R) -> Out {
        let mut buf = [0u8; 4];
        let a = r.next_u32();
        let b = r.next_u64();
        r.fill_bytes(&mut buf);
        (a, b, buf)
    }
}

// ---- rand_core 0.10 --------------------------------------------------------

#[cfg(feature = "rand_core_0_10")]
mod v10 {
    use super::*;
    use rand_core_0_10::{CryptoRng, Infallible, Rng, TryCryptoRng, TryRng};

    #[derive(Default)]
    pub struct Counter(pub State);
    impl TryRng for Counter {
        type Error = Infallible;
        fn try_next_u32(&mut self) -> Result<u32, Infallible> {
            Ok(self.0.word() as u32)
        }
        fn try_next_u64(&mut self) -> Result<u64, Infallible> {
            Ok(self.0.word())
        }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Infallible> {
            self.0.fill(dest);
            Ok(())
        }
    }
    impl TryCryptoRng for Counter {}

    pub struct Failing;
    impl TryRng for Failing {
        type Error = Fail;
        fn try_next_u32(&mut self) -> Result<u32, Fail> {
            Err(Fail)
        }
        fn try_next_u64(&mut self) -> Result<u64, Fail> {
            Err(Fail)
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Fail> {
            Err(Fail)
        }
    }
    impl TryCryptoRng for Failing {}

    /// Consume via the fallible traits
    pub fn consume<R: TryRng + TryCryptoRng>(r: &mut R) -> Result<Out, R::Error> {
        let mut buf = [0u8; 4];
        let a = r.try_next_u32()?;
        let b = r.try_next_u64()?;
        r.try_fill_bytes(&mut buf)?;
        Ok((a, b, buf))
    }

    /// Consume via the infallible traits
    pub fn consume_infallible<R: Rng + CryptoRng>(r: &mut R) -> Out {
        let mut buf = [0u8; 4];
        let a = r.next_u32();
        let b = r.next_u64();
        r.fill_bytes(&mut buf);
        (a, b, buf)
    }
}

// ---- 0.5 <-> 0.6 -----------------------------------------------------------

#[cfg(all(feature = "rand_core_0_5", feature = "rand_core_0_6"))]
mod v5_v6 {
    use super::*;
    use crate::{Wrap0_5, Wrap0_6};

    #[test]
    fn v5_as_v6() {
        assert_eq!(v6::consume(&mut Wrap0_5(v5::Counter::default())), DIRECT);
        assert!(v6::try_fill(&mut Wrap0_5(v5::Counter::default())).is_ok());
    }

    #[test]
    fn v6_as_v5() {
        assert_eq!(v5::consume(&mut Wrap0_6(v6::Counter::default())), DIRECT);
        assert!(v5::try_fill(&mut Wrap0_6(v6::Counter::default())).is_ok());
    }

    #[test]
    fn v5_as_v6_error_code() {
        let e = v6::try_fill(&mut Wrap0_5(v5::Failing)).unwrap_err();
        assert_eq!(e.code().map(|c| c.get()), Some(CODE));
    }

    #[test]
    fn v6_as_v5_error_code() {
        let e = v5::try_fill(&mut Wrap0_6(v6::Failing)).unwrap_err();
        assert_eq!(e.code().map(|c| c.get()), Some(CODE));
    }

    #[test]
    fn borrowed() {
        let mut rng = v5::Counter::default();
        assert_eq!(v6::consume(&mut Wrap0_5(&mut rng)), DIRECT);
        assert_eq!(rng.0 .0, 6);
    }
}

// ---- legacy -> 0.9 ---------------------------------------------------------

#[cfg(all(feature = "rand_core_0_5", feature = "rand_core_0_9"))]
mod v5_v9 {
    use super::*;
    use crate::{Error, Wrap0_5};
    use rand_core_0_9::TryRngCore;

    #[test]
    fn v5_as_v9() {
        assert_eq!(
            v9::consume(&mut Wrap0_5(v5::Counter::default())).unwrap(),
            VIA_FILL
        );
        assert_eq!(
            v9::consume_infallible(&mut Wrap0_5(v5::Counter::default()).unwrap_err()),
            VIA_FILL
        );
    }

    #[test]
    fn v5_as_v9_error() {
        match v9::consume(&mut Wrap0_5(v5::Failing)) {
            Err(Error::RandCore0_5(e)) => assert_eq!(e.code().map(|c| c.get()), Some(CODE)),
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn v9_as_v5() {
        assert_eq!(v5::consume(&mut Wrap0_9(v9::Counter::default())), DIRECT);
    }

    #[test]
    fn v9_as_v5_error() {
        let e = v5::try_fill(&mut Wrap0_9(v9::Failing)).unwrap_err();
        assert_eq!(
            e.code().map(|c| c.get()),
            Some(rand_core_0_5::Error::CUSTOM_START)
        );
    }

    #[test]
    #[should_panic]
    fn v9_as_v5_panics() {
        v5::consume(&mut Wrap0_9(v9::Failing));
    }

    use crate::Wrap0_9;
}

#[cfg(all(feature = "rand_core_0_6", feature = "rand_core_0_9"))]
mod v6_v9 {
    use super::*;
    use crate::{Error, Wrap0_6, Wrap0_9};
    use rand_core_0_9::TryRngCore;

    #[test]
    fn v6_as_v9() {
        assert_eq!(
            v9::consume(&mut Wrap0_6(v6::Counter::default())).unwrap(),
            VIA_FILL
        );
        assert_eq!(
            v9::consume_infallible(&mut Wrap0_6(v6::Counter::default()).unwrap_err()),
            VIA_FILL
        );
    }

    #[test]
    fn v6_as_v9_error() {
        match v9::consume(&mut Wrap0_6(v6::Failing)) {
            Err(Error::RandCore0_6(e)) => assert_eq!(e.code().map(|c| c.get()), Some(CODE)),
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn v9_as_v6() {
        assert_eq!(v6::consume(&mut Wrap0_9(v9::Counter::default())), DIRECT);
    }

    #[test]
    fn v9_as_v6_error() {
        let e = v6::try_fill(&mut Wrap0_9(v9::Failing)).unwrap_err();
        assert_eq!(
            e.code().map(|c| c.get()),
            Some(rand_core_0_6::Error::CUSTOM_START)
        );
    }

    #[test]
    #[should_panic]
    fn v9_as_v6_panics() {
        v6::consume(&mut Wrap0_9(v9::Failing));
    }
}

// ---- legacy -> 0.10 --------------------------------------------------------

#[cfg(all(feature = "rand_core_0_5", feature = "rand_core_0_10"))]
mod v5_v10 {
    use super::*;
    use crate::{Error, Wrap0_10, Wrap0_5};
    use rand_core_0_10::UnwrapErr;

    #[test]
    fn v5_as_v10() {
        assert_eq!(
            v10::consume(&mut Wrap0_5(v5::Counter::default())).unwrap(),
            VIA_FILL
        );
        assert_eq!(
            v10::consume_infallible(&mut UnwrapErr(Wrap0_5(v5::Counter::default()))),
            VIA_FILL
        );
    }

    #[test]
    fn v5_as_v10_error() {
        match v10::consume(&mut Wrap0_5(v5::Failing)) {
            Err(Error::RandCore0_5(e)) => assert_eq!(e.code().map(|c| c.get()), Some(CODE)),
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn v10_as_v5() {
        assert_eq!(v5::consume(&mut Wrap0_10(v10::Counter::default())), DIRECT);
    }

    #[test]
    fn v10_as_v5_error() {
        let e = v5::try_fill(&mut Wrap0_10(v10::Failing)).unwrap_err();
        assert_eq!(
            e.code().map(|c| c.get()),
            Some(rand_core_0_5::Error::CUSTOM_START)
        );
    }

    #[test]
    #[should_panic]
    fn v10_as_v5_panics() {
        v5::consume(&mut Wrap0_10(v10::Failing));
    }
}

#[cfg(all(feature = "rand_core_0_6", feature = "rand_core_0_10"))]
mod v6_v10 {
    use super::*;
    use crate::{Error, Wrap0_10, Wrap0_6};
    use rand_core_0_10::UnwrapErr;

    #[test]
    fn v6_as_v10() {
        assert_eq!(
            v10::consume(&mut Wrap0_6(v6::Counter::default())).unwrap(),
            VIA_FILL
        );
        assert_eq!(
            v10::consume_infallible(&mut UnwrapErr(Wrap0_6(v6::Counter::default()))),
            VIA_FILL
        );
    }

    #[test]
    fn v6_as_v10_error() {
        match v10::consume(&mut Wrap0_6(v6::Failing)) {
            Err(Error::RandCore0_6(e)) => assert_eq!(e.code().map(|c| c.get()), Some(CODE)),
            other => panic!("unexpected: {:?}", other),
        }
    }

    #[test]
    fn v10_as_v6() {
        assert_eq!(v6::consume(&mut Wrap0_10(v10::Counter::default())), DIRECT);
    }

    #[test]
    fn v10_as_v6_error() {
        let e = v6::try_fill(&mut Wrap0_10(v10::Failing)).unwrap_err();
        assert_eq!(
            e.code().map(|c| c.get()),
            Some(rand_core_0_6::Error::CUSTOM_START)
        );
    }

    #[test]
    #[should_panic]
    fn v10_as_v6_panics() {
        v6::consume(&mut Wrap0_10(v10::Failing));
    }
}

// ---- 0.9 <-> 0.10 ----------------------------------------------------------

#[cfg(all(feature = "rand_core_0_9", feature = "rand_core_0_10"))]
mod v9_v10 {
    use super::*;
    use crate::{Wrap0_10, Wrap0_9};

    #[test]
    fn v9_as_v10() {
        assert_eq!(
            v10::consume(&mut Wrap0_9(v9::Counter::default())).unwrap(),
            DIRECT
        );
        assert_eq!(
            v10::consume_infallible(&mut Wrap0_9(v9::Counter::default())),
            DIRECT
        );
        assert!(v10::consume(&mut Wrap0_9(v9::Failing)).is_err());
    }

    #[test]
    fn v10_as_v9() {
        assert_eq!(
            v9::consume(&mut Wrap0_10(v10::Counter::default())).unwrap(),
            DIRECT
        );
        assert!(v9::consume(&mut Wrap0_10(v10::Failing)).is_err());
    }
}
