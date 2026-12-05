use core::ops::{Deref, DerefMut};

/// Pads a value to a 128-byte cache line.
///
/// 128 bytes (rather than the usual 64) also covers Intel's adjacent-line
/// prefetcher, which can otherwise pull a neighbouring line and reintroduce
/// false sharing between the producer and consumer cursors.
#[repr(align(128))]
#[derive(Debug, Default)]
pub struct Padded<T>(pub T);

impl<T> Padded<T> {
    /// Wrap a value.
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Unwrap the value.
    #[inline]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for Padded<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for Padded<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
