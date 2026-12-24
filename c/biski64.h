#ifndef BISKI64_H
#define BISKI64_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * @brief Weyl sequence additive constant: floor(2^64 / phi).
 */
#define BISKI64_WEYL_INC 0x9e3779b97f4a7c15ULL

/**
 * @brief State structure for the biski64 PRNG.
 *
 * Holds the internal 192-bit state required by the biski64 algorithm.
 * Initialize via biski64_seed() or biski64_stream().
 */
typedef struct {
    uint64_t fast_loop;
    uint64_t mix;
    uint64_t loop_mix;
} biski64_state;

static inline uint64_t biski64_rotl64(const uint64_t x, int k) {
    return (x << k) | (x >> (64 - k));
}

static inline uint64_t biski64_splitmix64_next(uint64_t *seed_state) {
    uint64_t z = (*seed_state += 0x9e3779b97f4a7c15ULL);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return z ^ (z >> 31);
}

/**
 * @brief Generates the next 64-bit pseudo-random number from a biski64 instance.
 */
static inline uint64_t biski64_next(biski64_state *state) {
    const uint64_t output = state->mix + state->loop_mix;
    const uint64_t old_loop_mix = state->loop_mix;

    state->loop_mix = state->fast_loop ^ state->mix;
    state->mix = biski64_rotl64(state->mix, 53) +
                 biski64_rotl64(old_loop_mix, 22);
    state->fast_loop += BISKI64_WEYL_INC;

    return output;
}

static inline void biski64_warmup(biski64_state *state) {
    for (int i = 0; i < 16; ++i) {
        (void)biski64_next(state);
    }
}

/**
 * @brief Initializes a biski64 state from a single 64-bit seed.
 */
static inline void biski64_seed(biski64_state *state, uint64_t seed) {
    uint64_t seeder_state = seed;

    state->fast_loop = biski64_splitmix64_next(&seeder_state);
    state->mix       = biski64_splitmix64_next(&seeder_state);
    state->loop_mix  = biski64_splitmix64_next(&seeder_state);

    biski64_warmup(state);
}

/**
 * @brief Initializes a biski64 state for a specific stream in a parallel setup.
 *
 * Partitions the 2^64 Weyl ring into total_streams disjoint arcs, guaranteeing
 * that streams cannot collide in internal state for floor((2^64 - 1) / total_streams)
 * steps. Caller must ensure total_streams >= 1 and stream_index < total_streams.
 */
static inline void biski64_stream(biski64_state *state, uint64_t seed,
                                  uint64_t stream_index, uint64_t total_streams) {
    uint64_t seeder_state = seed;

    uint64_t base_fast_loop = biski64_splitmix64_next(&seeder_state);
    state->mix              = biski64_splitmix64_next(&seeder_state);
    state->loop_mix         = biski64_splitmix64_next(&seeder_state);

    if (total_streams > 1) {
        uint64_t cycles_per_stream = UINT64_MAX / total_streams;
        uint64_t offset = stream_index * cycles_per_stream * BISKI64_WEYL_INC;
        state->fast_loop = base_fast_loop + offset;
    } else {
        state->fast_loop = base_fast_loop;
    }

    biski64_warmup(state);
}

#ifdef __cplusplus
}
#endif

#endif /* BISKI64_H */
