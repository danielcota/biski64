import java.util.random.RandomGenerator;

/**
 * Biski64 is a high-performance pseudo-random number generator (PRNG)
 * with a guaranteed minimum period of 2^64. It is designed for
 * non-cryptographic applications where speed and statistical quality are important.
 * <p>
 * <strong>Important Note on Parallel Usage:</strong> Instances of this class are NOT thread-safe.
 * To use this generator in a multi-threaded environment, each thread must have its own
 * distinct instance of {@code Biski64}, initialized as a unique stream.
 */
public class Biski64 implements RandomGenerator {
    private static final long WEYL_INC = 0x9e3779b97f4a7c15L;

    protected long fastLoop;
    protected long mix;
    protected long loopMix;

    /**
     * Creates a new Biski64 generator for a single stream. The seed is
     * initialized using a value derived from {@code System.nanoTime()}.
     */
    public Biski64() {
        this(System.nanoTime());
    }

    /**
     * Creates a new Biski64 generator for a single stream using a specific seed.
     *
     * @param seed the initial seed
     */
    public Biski64(long seed) {
        setSeed(seed);
    }

    /**
     * Creates a new Biski64 generator for a given stream in a multi-stream setup.
     * A seed is generated automatically.
     *
     * @param streamIndex     the index of the stream (from 0 to totalNumStreams-1)
     * @param totalNumStreams the total number of streams
     * @throws IllegalArgumentException if stream parameters are invalid.
     */
    public Biski64(int streamIndex, int totalNumStreams) {
        long initialSeed = System.nanoTime() ^ Thread.currentThread().threadId()
                ^ (((long) streamIndex << 32) | (totalNumStreams & 0xffffffffL));
        setSeedForStream(initialSeed, streamIndex, totalNumStreams);
    }

    /**
     * Creates a new Biski64 generator for a given stream using a specific seed.
     *
     * @param seed            the initial seed for all streams
     * @param streamIndex     the index of the stream (from 0 to totalNumStreams-1)
     * @param totalNumStreams the total number of streams
     * @throws IllegalArgumentException if stream parameters are invalid.
     */
    public Biski64(long seed, int streamIndex, int totalNumStreams) {
        setSeedForStream(seed, streamIndex, totalNumStreams);
    }

    private void warmup() {
        for (int i = 0; i < 16; i++) {
            nextLong();
        }
    }

    /**
     * Reseeds this generator for use as a single stream. The three internal
     * state variables are derived from the given seed using SplitMix64,
     * matching the C and Rust reference implementations bit-for-bit.
     *
     * @param seed the initial seed
     */
    public void setSeed(long seed) {
        long seederState = seed;
        seederState += 0x9e3779b97f4a7c15L;
        this.fastLoop = splitMix64Mix(seederState);

        seederState += 0x9e3779b97f4a7c15L;
        this.mix = splitMix64Mix(seederState);

        seederState += 0x9e3779b97f4a7c15L;
        this.loopMix = splitMix64Mix(seederState);

        warmup();
    }

    /**
     * Initializes or reseeds this generator for a specific stream in a
     * multi-stream environment. Partitions the 2^64 Weyl ring into
     * {@code totalNumStreams} disjoint arcs so streams cannot collide in state
     * for {@code floor((2^64 - 1) / totalNumStreams)} outputs.
     *
     * @param seed            The base seed for all streams.
     * @param streamIndex     The index of this specific stream (0 to totalNumStreams-1).
     * @param totalNumStreams The total number of streams being used.
     * @throws IllegalArgumentException if stream parameters are invalid.
     */
    public void setSeedForStream(long seed, int streamIndex, int totalNumStreams) {
        if (totalNumStreams < 1) {
            throw new IllegalArgumentException("Total number of streams must be at least 1.");
        }
        if (streamIndex < 0 || streamIndex >= totalNumStreams) {
            throw new IllegalArgumentException("Stream index must be between 0 and totalNumStreams-1.");
        }

        long seederState = seed;
        seederState += 0x9e3779b97f4a7c15L;
        long baseFastLoop = splitMix64Mix(seederState);

        seederState += 0x9e3779b97f4a7c15L;
        this.mix = splitMix64Mix(seederState);

        seederState += 0x9e3779b97f4a7c15L;
        this.loopMix = splitMix64Mix(seederState);

        if (totalNumStreams > 1) {
            long cyclesPerStream = Long.divideUnsigned(-1L, totalNumStreams);
            long offset = (long) streamIndex * cyclesPerStream * WEYL_INC;
            this.fastLoop = baseFastLoop + offset;
        } else {
            this.fastLoop = baseFastLoop;
        }

        warmup();
    }

    /**
     * SplitMix64 output mixer (Stafford variant 13).
     *
     * @param z The incremented SplitMix64 state value.
     * @return A well-mixed 64-bit value.
     */
    public static long splitMix64Mix(long z) {
        z = (z ^ (z >>> 30)) * 0xbf58476d1ce4e5b9L;
        z = (z ^ (z >>> 27)) * 0x94d049bb133111ebL;
        return z ^ (z >>> 31);
    }

    /**
     * Returns the next pseudorandom {@code long} value from this generator's sequence.
     *
     * @return the next pseudorandom {@code long} value
     */
    @Override
    public long nextLong() {
        final long output = this.mix + this.loopMix;
        final long oldLoopMix = this.loopMix;

        this.loopMix = this.fastLoop ^ this.mix;
        this.mix = Long.rotateLeft(this.mix, 53) + Long.rotateLeft(oldLoopMix, 22);
        this.fastLoop += WEYL_INC;

        return output;
    }

    /**
     * Returns a pseudorandom hexadecimal string of the specified length.
     * Characters are from '0'-'9' and 'a'-'f'.
     *
     * @param length the desired length of the hex string.
     * @return a random hex string of the specified length.
     */
    public String randomHexString(int length) {
        if (length < 0) {
            throw new IllegalArgumentException("length must be non-negative");
        }
        if (length == 0) {
            return "";
        }
        StringBuilder sb = new StringBuilder(length);
        while (sb.length() < length) {
            long r = nextLong();
            sb.append(String.format("%016x", r));
        }
        return sb.substring(0, length);
    }

    public static void main(String[] args) {
        System.out.println("--- Single Stream Demonstration ---");
        Biski64 rng = new Biski64(12345L);
        System.out.println("5 random longs from a single stream (Seed: 12345L):");
        for (int i = 0; i < 5; i++) {
            System.out.printf("  %d: %016x%n", i + 1, rng.nextLong());
        }

        System.out.println("\n--- Multi-Stream Demonstration ---");
        final long sharedSeed = 67890L;
        final int numStreams = 2;
        System.out.printf("Generating 3 values from %d parallel streams (Shared Seed: %dL):%n", numStreams, sharedSeed);

        Biski64[] streams = new Biski64[numStreams];
        for (int i = 0; i < numStreams; i++) {
            streams[i] = new Biski64(sharedSeed, i, numStreams);
        }
        for (int i = 0; i < 3; i++) {
            System.out.printf("  Stream 0: %016x | Stream 1: %016x%n",
                    streams[0].nextLong(), streams[1].nextLong());
        }
    }
}
