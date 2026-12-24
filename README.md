# biski64: Fast and Robust Pseudo-Random Number Generator

This repository contains `biski64`, an extremely fast pseudo-random number generator (PRNG) with a guaranteed minimum period of 2^64. It is designed for non-cryptographic applications where speed and statistical quality are important.

The library is available on [crates.io](https://crates.io/crates/biski64) and the documentation can be found on [docs.rs](https://docs.rs/biski64).

## Features

* **High Performance:** - Significantly faster than standard library generators and modern high-speed PRNGs like `xoroshiro128++` and `xoshiro256++`.
* **Exceptional Statistical Quality:** - Easily passes BigCrush, SmokeRand (`full`), and terabytes of PractRand (including expanded `-te 1 -tf 2` testing). [Scaled down versions](#scaled-down-testing) show even better mixing efficiency than well respected PRNGs like JSF.
* **Guaranteed Minimum Period:** - Incorporates a 64-bit Weyl sequence to ensure a minimum period of 2^64.
* **Proven Injectivity:** - Invertible algorithm with proven injectivity via Z3 Prover.
* **Rust Ecosystem Integration:** - The library is `no_std` compatible and implements the standard `RngCore` and `SeedableRng` traits from `rand_core` for easy use.
* **C Integration:** - Header-only (`c/biski64.h`), only requires `stdint.h`.


## Rust Installation

Add `biski64` and `rand` to your `Cargo.toml` dependencies:

```toml
[dependencies]
biski64 = "0.4.0"
rand = "0.9"
```

### Basic Usage

```rust
use rand::{RngCore, SeedableRng};
use biski64::Biski64Rng;

let mut rng = Biski64Rng::seed_from_u64(12345);
let num = rng.next_u64();
```

## Performance

* **Rust:**
```
  biski64            0.401 ns/call
  xoshiro256++       0.610 ns/call
  xoroshiro128++     0.883 ns/call
```

* **C:**
```
  biski64            0.368 ns/call
  wyrand             0.368 ns/call
  sfc64              0.368 ns/call
  xoshiro256++       0.552 ns/call
  xoroshiro128++     0.732 ns/call
  PCG128_XSL_RR_64   1.197 ns/call
```

* **Java:**
```
  biski64            0.491 ns/call
  xoshiro256++       0.739 ns/call
  xoroshiro128++     0.790 ns/call
  ThreadLocalRandom  0.846 ns/call
  Java.util.Random   5.315 ns/call
```
*Tested on an AMD Ryzen 9 7950X3D*


## Rust Algorithm

```rust
// In the actual implementation, these are fields of the Biski64Rng struct.
let (mut fast_loop, mut mix, mut loop_mix) = (0u64, 0u64, 0u64);

#[inline(always)]
pub fn next_u64(&mut self) -> u64 {
    // The output is calculated from the current state.
    let output = self.mix.wrapping_add(self.loop_mix);

    (self.fast_loop, self.mix, self.loop_mix) = (
        self.fast_loop.wrapping_add(0x9e3779b97f4a7c15),
        self.mix.rotate_left(53).wrapping_add(self.loop_mix.rotate_left(22)),
        self.fast_loop ^ self.mix,
    );

    output
}
```


## C Algorithm

```c
// Helper for rotation
static inline uint64_t rotateLeft(const uint64_t x, int k) {
    return (x << k) | (x >> (64 - k));
}

uint64_t biski64() {
  uint64_t output = mix + loopMix;
  uint64_t oldLoopMix = loopMix;

  loopMix = fast_loop ^ mix;
  mix = rotateLeft(mix, 53) + rotateLeft(oldLoopMix, 22);

  fast_loop += 0x9e3779b97f4a7c15ULL;

  return output;
}
```


## Java Algorithm

```java
public long nextLong() {
  final long output = mix + loopMix;
  final long oldLoopMix = loopMix;

  loopMix = fastLoop ^ mix;
  mix = Long.rotateLeft( mix, 53 ) + Long.rotateLeft( oldLoopMix, 22 );
  fastLoop += 0x9e3779b97f4a7c15L;

  return output;
}
```


*(Note: See `c/biski64.h`, `src/lib.rs`, and `java/Biski64.java` for full seeding and usage examples.)*


## Parallel Streams

`biski64` is well-suited for parallel applications, and parallel streams can be implemented as follows:
* Randomly seed `mix`, and `loop_mix` for each stream as normal.
* To ensure maximal separation between sequences, space starting values for each stream's `fast_loop`:
```
uint64_t cycles_per_stream = (2^64 - 1) / num_streams;
fast_loop = i * cycles_per_stream * 0x9e3779b97f4a7c15ULL;
```
*where i is the stream index (0, 1, 2, ...) as demonstrated in the C, Rust and Java example code.*


## Scaled Down Testing

A key test for any random number generator is to see how it performs when its internal state is drastically reduced. This allows for practical testing of the core mixing algorithm. `biski64` performs exceptionally well in this regard.

| State Variable Size | Total State | Constants `(r1, r2, C)` | PractRand 0.96 Failure |
| ------------- | ------------- | ------------- | ------------- |
| 8-bit | 24 bits | `(7, 2, 0x9f)` | [2^22 bytes (4 MB)](https://github.com/danielcota/biski64/blob/main/tests/practrand_8bit_out.txt) |
| 16-bit | 48 bits | `(12, 5, 0x9e37)` | [2^38 bytes (256 GB)](https://github.com/danielcota/biski64/blob/main/tests/practrand_16bit_out.txt) *(2^40 bytes / 1 TB on PractRand 0.94)* |
| 32-bit | 96 bits | `(27, 10, 0x9e3779b9)` | [did not fail, tested to 2^47 bytes (128 TB)](https://github.com/danielcota/biski64/blob/main/tests/practrand_32bit_out.txt) |
| 64-bit | 192 bits | `(53, 22, 0x9e3779b97f4a7c15)` | [did not fail, tested to 2^47 bytes (128 TB)](https://github.com/danielcota/biski64/blob/main/tests/practrand_64bit_out.txt) |

The results for the 8-bit and 16-bit scaled down versions show that `biski64` exceeds the mixing efficiency (in terms of PractRand bytes passed per total state size) of even the [well respected and tested JSF PRNG](https://www.pcg-random.org/posts/bob-jenkins-small-prng-passes-practrand.html).

For comparison (PractRand 0.94, matching the JSF benchmark):

| PRNG | Total State | PractRand Failure | Ratio (failed exponent/state bits) |
| ------------- | ------------- | ------------- | ------------- |
| biski(8-bit) | 24 bits | 2^22 bytes | **91.7%** |
| jsf8 | 32 bits | 2^28 bytes | 87.5% |

| PRNG | Total State | PractRand Failure | Ratio (failed exponent/state bits) |
| ------------- | ------------- | ------------- | ------------- |
| biski(16-bit) | 48 bits | 2^40 bytes | **83.3%** |
| jsf16 | 64 bits | 2^47 bytes | 73.4% |

The scaled down test results for `biski64` indicate strong performance of its core mixing algorithm (suggesting that the strong performance at full 64-bit size is not a result simply of a large state, but of its robust mixing performance).


## Additional Statistical Testing

In addition to standard PractRand and BigCrush:

* **PractRand 0.96 Expanded (`-te 1 -tf 2`):** [Tested to 32 TB (2^45 bytes)](https://github.com/danielcota/biski64/blob/main/tests/practrand_64bit_te1_tf2_out.txt) with 0 anomalies across 3,587 test results.
* **SmokeRand (`full` battery):** Passed 65/65 tests with 0 failures and 0 suspicious results (Quality 4.00/4.00).


## BigCrush Comparison

BigCrush was run 100 times on `biski64` (and multiple reference PRNGs).

Assuming test failure with a p-value below 0.001 or above 0.999 implies a 0.2% probability of a single test yielding a "false positive" purely by chance with an ideal generator. Running BigCrush 100 times (for a total of 25400 sub-tests), around 50.8 such chance "errors" would be anticipated.

```
biski64, 54 failed subtests (out of 25400 total)
  1 subtest failed THREE times
  2 subtests failed twice

wyrand, 55 failed subtests (out of 25400 total)
  1 subtest failed THREE times
  5 subtests failed twice

sfc64, 70 failed subtests (out of 25400 total)
  1 subtest failed THREE times
  12 subtests failed twice

xoroshiro128++, 54 failed subtests (out of 25400 total)
  1 subtest failed FOUR times
  4 subtests failed twice

xoroshiro256++, 60 failed subtests (out of 25400 total)
  1 subtest failed THREE times
  5 subtests failed twice

pcg128_xsl_rr_64, 47 failed subtests (out of 25400 total)
  1 subtest failed FIVE times
  4 subtests failed twice
```


## Design

Motivated by M.E. O'Neill's post, [Does It Beat the Minimal Standard](https://www.pcg-random.org/posts/does-it-beat-the-minimal-standard.html), the initial design for `biski64` used a scaled down version with 8-bit state variables for fast iteration with PractRand.

Once the 5-operation bijective structure was settled on, parameters were selected by optimizing the mixing algebra directly at each bit width `w` rather than naively scaling constants:

1. **Weyl Constant (`0x9e3779b97f4a7c15`):** Uses the golden-ratio constant `floor(2^w / φ) | 1`, which is odd (guaranteeing a full `2^w` Weyl cycle) and avoids short-stride modular resonances in the counter.
2. **Rotation Constants (`r1 = 53, r2 = 22`):** Exhaustively screened across all 3,969 64-bit `(r1, r2)` pairs for strict avalanche (16-round 64x64 SAC), short-lag distance, and multi-terabyte XOR Hamming-weight distribution. The optimal pair satisfies four key structural properties:
   * Full odd/even ring coupling (`gcd(r1, w) = 1`, `gcd(r2, w) = 2`, `gcd(|r1 - r2|, w) = 1`).
   * Downward carry-wrap on `mix` (`r1 > w/2`, i.e. rotating `mix` right by 11 bits so carry-saturated upper bits wrap directly back into bit 0 on every step).
   * Maximal circular separation between `r1` and `r2` (`|r1 - r2| = w/2 - 1 = 31`), suppressing 1-step MSB differential trails in birthday-spacings tests (`BDayS2`).
   * Strong lag-2 branch separation (`2*r1` far from `r2 (mod w)`, circular distance 20) and maximal short-lag distance across lags 1-4 (`minLD = 9`).
3. **Full-Suite Verification:** Confirmed across 100x TestU01 BigCrush, SmokeRand `full`, PractRand 0.96 expanded (`-te 1 -tf 2` to 32 TB), and 128 TB PractRand 0.96 runs on both 32-bit and 64-bit variants.


## Version History

* **0.4.0**
  * Updated the rotation constants to `(53, 22)` and the Weyl increment to the golden-ratio constant `0x9e3779b97f4a7c15` (and matching per-width optimal constants for scaled-down 8/16/32-bit tests). This resolves failures reported under PractRand 0.96 expanded testing (`-te 1 -tf 2`), SmokeRand's `hamming_distr` test, and `BDayS2` at 16-bit, while keeping the exact same 5-operation structure and performance.
  * **Breaking change:** Output sequences differ from `0.3.x` for the same seed.
  * Refactored C implementation into a header-only library (`c/biski64.h`) with a separate demo (`c/biski64_demo.c`).
  * Fixed Java implementation compile issues and `setSeed` SplitMix64 stepping; updated Rust `SeedableRng::seed_from_u64` and `from_seed([u8; 32])` for full 256-bit seed ingestion and cross-language bit-for-bit parity across C, Rust, and Java.
* **0.3.x**
  * Initial public release of `biski64` (Rust crate, C, and Java implementations, Z3 injectivity proof, and initial PractRand / BigCrush benchmarks).


## Notes
Created by Daniel Cota and named after his cat Biscuit - a small and fast Egyptian Mau.
