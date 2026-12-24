#include <inttypes.h>
#include <stdio.h>
#include "biski64.h"

int main(void) {
    printf("--- biski64 Single-Threaded Test ---\n");
    biski64_state rng_state;
    uint64_t seed = 12345ULL;

    biski64_seed(&rng_state, seed);

    printf("Seed: %" PRIu64 "\n", seed);
    printf("Initial State -> fast_loop: %016" PRIx64 ", mix: %016" PRIx64 ", loop_mix: %016" PRIx64 "\n",
           rng_state.fast_loop, rng_state.mix, rng_state.loop_mix);

    printf("Generating 5 pseudo-random numbers:\n");
    for (int i = 0; i < 5; i++) {
        printf("  %d: %016" PRIx64 "\n", i + 1, biski64_next(&rng_state));
    }
    printf("\n");

    printf("--- biski64 Parallel Streams Test ---\n");
    biski64_state stream_state_0;
    biski64_state stream_state_1;
    uint64_t base_seed = 67890ULL;
    uint64_t total_streams = 2;

    biski64_stream(&stream_state_0, base_seed, 0, total_streams);
    biski64_stream(&stream_state_1, base_seed, 1, total_streams);

    printf("Base Seed: %" PRIu64 ", Total Streams: %" PRIu64 "\n\n", base_seed, total_streams);
    printf("Stream 0 Initial State -> fast_loop: %016" PRIx64 "\n", stream_state_0.fast_loop);
    printf("Stream 1 Initial State -> fast_loop: %016" PRIx64 "\n\n", stream_state_1.fast_loop);

    printf("Generating 3 numbers from each stream:\n");
    for (int i = 0; i < 3; i++) {
        printf("  Stream 0: %016" PRIx64 " | Stream 1: %016" PRIx64 "\n",
               biski64_next(&stream_state_0),
               biski64_next(&stream_state_1));
    }

    return 0;
}
