//! biski64: A fast, 64-bit PRNG that implements the rand_core traits.
//!
//! This library provides `Biski64Rng`, a fast, robust, non-cryptographic PRNG
//! with a guaranteed minimum period of 2^64. It is designed for applications where
//! speed and statistical quality are important.

#![no_std]

use rand_core::{RngCore, SeedableRng};

const WEYL_INC: u64 = 0x9e3779b97f4a7c15;

// Helper struct for seeding. This is a complete SplitMix64 PRNG.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

/// An instance of the `biski64` pseudo-random number generator.
///
/// `Biski64Rng` is a fast, robust, non-cryptographic PRNG with a guaranteed
/// minimum period of 2^64. It is designed for applications where speed and statistical
/// quality are important.
///
/// This generator implements the `RngCore` and `SeedableRng` traits from the
/// `rand_core` crate, allowing it to be used as a drop-in replacement for
/// other PRNGs in the Rust ecosystem.
///
/// # Example
/// ```
/// use biski64::Biski64Rng;
/// use rand_core::{RngCore, SeedableRng};
///
/// // Create a new generator from a seed
/// let mut rng = Biski64Rng::seed_from_u64(42);
///
/// // Generate a random u64 number
/// let num = rng.next_u64();
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Biski64Rng {
    fast_loop: u64,
    mix: u64,
    loop_mix: u64,
}

impl Biski64Rng {
    #[inline]
    fn warmup(&mut self) {
        for _ in 0..16 {
            self.next_u64();
        }
    }

    /// Creates a new `Biski64Rng` for a specific stream in a parallel setup.
    ///
    /// Partitions the 2^64 Weyl ring into `total_streams` disjoint arcs,
    /// guaranteeing that streams cannot collide in internal state for
    /// `floor((2^64 - 1) / total_streams)` outputs. Produces identical sequences
    /// to the C and Java reference implementations for the same arguments.
    ///
    /// # Arguments
    /// * `seed`: The master seed for all streams.
    /// * `stream_index`: The index of this stream (from 0 to `total_streams` - 1).
    /// * `total_streams`: The total number of streams being created.
    ///
    /// # Panics
    /// Panics if `total_streams` is 0 or if `stream_index` is not less than `total_streams`.
    pub fn from_seed_for_stream(seed: u64, stream_index: u64, total_streams: u64) -> Self {
        assert!(total_streams >= 1, "Total number of streams must be at least 1.");
        assert!(stream_index < total_streams, "Stream index must be less than total streams.");

        let mut seeder = SplitMix64::new(seed);
        let base_fast_loop = seeder.next();
        let mix = seeder.next();
        let loop_mix = seeder.next();

        let fast_loop = if total_streams > 1 {
            let cycles_per_stream = u64::MAX / total_streams;
            let offset = stream_index
                .wrapping_mul(cycles_per_stream)
                .wrapping_mul(WEYL_INC);
            base_fast_loop.wrapping_add(offset)
        } else {
            base_fast_loop
        };

        let mut rng = Self {
            fast_loop,
            mix,
            loop_mix,
        };
        rng.warmup();
        rng
    }
}

impl RngCore for Biski64Rng {
    #[inline(always)]
    fn next_u64(&mut self) -> u64 {
        let output = self.mix.wrapping_add(self.loop_mix);

        (self.fast_loop, self.mix, self.loop_mix) = (
            self.fast_loop.wrapping_add(WEYL_INC),
            self.mix.rotate_left(53).wrapping_add(self.loop_mix.rotate_left(22)),
            self.fast_loop ^ self.mix,
        );

        output
    }

    #[inline(always)]
    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        rand_core::impls::fill_bytes_via_next(self, dest)
    }
}

impl SeedableRng for Biski64Rng {
    type Seed = [u8; 32];

    /// Creates a new `Biski64Rng` from a 64-bit seed using `SplitMix64` and a
    /// 16-iteration warm-up. Produces identical sequences to the C and Java
    /// reference implementations for the same seed.
    fn seed_from_u64(seed: u64) -> Self {
        Self::from_seed_for_stream(seed, 0, 1)
    }

    /// Creates a new `Biski64Rng` from a 32-byte seed, incorporating all 256 bits
    /// of entropy into the initial state before applying a 16-iteration warm-up.
    fn from_seed(seed: Self::Seed) -> Self {
        let s0 = u64::from_le_bytes(seed[0..8].try_into().unwrap());
        let s1 = u64::from_le_bytes(seed[8..16].try_into().unwrap());
        let s2 = u64::from_le_bytes(seed[16..24].try_into().unwrap());
        let s3 = u64::from_le_bytes(seed[24..32].try_into().unwrap());

        let mut seeder = SplitMix64::new(s0 ^ s3.rotate_left(17));
        let fast_loop = seeder.next() ^ s1;
        let mix = seeder.next() ^ s2;
        let loop_mix = seeder.next() ^ s3;

        let mut rng = Self {
            fast_loop,
            mix,
            loop_mix,
        };
        rng.warmup();
        rng
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequence_from_known_seed() {
        // Known reference vectors matching C (biski64.h) and Java (Biski64.java).
        let mut rng = Biski64Rng::seed_from_u64(12345);
        assert_eq!(rng.next_u64(), 0x26b23e9ce46ce1d7);
        assert_eq!(rng.next_u64(), 0x8015959f724def55);
        assert_eq!(rng.next_u64(), 0x0e6e709a5da19a7d);
        assert_eq!(rng.next_u64(), 0x801e17cce7d0dcb2);
        assert_eq!(rng.next_u64(), 0x88becadd526a4b25);
    }

    #[test]
    fn test_seed_from_u64_is_deterministic() {
        let mut rng1 = Biski64Rng::seed_from_u64(42);
        let mut rng2 = Biski64Rng::seed_from_u64(42);
        assert_eq!(rng1.next_u64(), rng2.next_u64());
    }

    #[test]
    fn test_from_seed_uses_all_bytes() {
        let seed_a = [0u8; 32];
        let mut seed_b = [0u8; 32];
        seed_b[31] = 1;

        let mut rng_a = Biski64Rng::from_seed(seed_a);
        let mut rng_b = Biski64Rng::from_seed(seed_b);
        assert_ne!(rng_a.next_u64(), rng_b.next_u64());
    }

    #[test]
    fn test_parallel_streams_known_vectors() {
        let mut stream0 = Biski64Rng::from_seed_for_stream(67890, 0, 2);
        let mut stream1 = Biski64Rng::from_seed_for_stream(67890, 1, 2);

        assert_eq!(stream0.next_u64(), 0xc5ba2ee96a5a84c5);
        assert_eq!(stream1.next_u64(), 0xe7bb7f5cc1c6b11f);
        assert_eq!(stream0.next_u64(), 0xebda428aa127b9a0);
        assert_eq!(stream1.next_u64(), 0x5b12c13297834eba);
        assert_eq!(stream0.next_u64(), 0xb14befb979204c86);
        assert_eq!(stream1.next_u64(), 0xb7cc6f0d137df7db);
    }
}
