//! Tiny PRNG and test-data generators (no dependencies).

/// SplitMix64.
#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, n).
    #[inline]
    pub fn below(&mut self, n: u64) -> u64 {
        ((self.next_u64() as u128 * n as u128) >> 64) as u64
    }
    /// Uniform in [0, 1).
    #[inline]
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// Samples from a discrete distribution by inverse CDF over a cumulative table.
pub struct Sampler {
    cdf: Vec<f64>,
}

impl Sampler {
    pub fn new(weights: &[f64]) -> Self {
        let total: f64 = weights.iter().sum();
        let mut acc = 0.0;
        let cdf = weights
            .iter()
            .map(|w| {
                acc += w / total;
                acc
            })
            .collect();
        Sampler { cdf }
    }
    pub fn sample(&self, rng: &mut Rng) -> usize {
        let u = rng.unit();
        self.cdf.partition_point(|&c| c <= u).min(self.cdf.len() - 1)
    }
}

/// Shannon entropy (bits/symbol) of a distribution given by weights.
pub fn entropy(weights: &[f64]) -> f64 {
    let t: f64 = weights.iter().sum();
    weights
        .iter()
        .filter(|&&w| w > 0.0)
        .map(|&w| {
            let p = w / t;
            -p * p.log2()
        })
        .sum()
}

/// Empirical entropy of a byte string.
pub fn byte_entropy(data: &[u8]) -> f64 {
    let h = crate::histogram(data);
    entropy(&h.iter().map(|&c| c as f64).collect::<Vec<_>>())
}

/// Geometric weights r^i over 256 symbols with entropy close to `target`
/// bits (found by bisection on r in (0, 1]).
pub fn geometric_weights(target: f64) -> Vec<f64> {
    let make = |r: f64| (0..256).map(|i| r.powi(i)).collect::<Vec<f64>>();
    let (mut lo, mut hi) = (1e-6f64, 1.0f64);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if entropy(&make(mid)) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    make(0.5 * (lo + hi))
}

/// `n` bytes from a geometric distribution of about `bits` entropy, with the
/// symbol order shuffled by a fixed permutation so codes are not monotone.
pub fn skewed(n: usize, bits: f64, seed: u64) -> Vec<u8> {
    let w = geometric_weights(bits);
    let s = Sampler::new(&w);
    let mut rng = Rng::new(seed);
    let mut perm: Vec<u8> = (0..=255).collect();
    for i in (1..256).rev() {
        perm.swap(i, rng.below(i as u64 + 1) as usize);
    }
    (0..n).map(|_| perm[s.sample(&mut rng)]).collect()
}

/// Uniform random bytes.
pub fn uniform(n: usize, seed: u64) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    (0..n).map(|_| rng.next_u64() as u8).collect()
}

/// `n` copies of one byte.
pub fn constant(n: usize, b: u8) -> Vec<u8> {
    vec![b; n]
}

/// English-like text: a generated vocabulary of pseudo-words (letters drawn
/// with English letter frequencies, lengths 1..=10), words drawn by Zipf
/// (s = 1.0) over 4000 ranks, separated by spaces, with occasional
/// capitalisation, commas, full stops and newlines.
pub fn english(n: usize, seed: u64) -> Vec<u8> {
    const LETTERS: &[u8] = b"etaoinshrdlcumwfgypbvkjxqz";
    const FREQ: [f64; 26] = [
        12.7, 9.1, 8.2, 7.5, 7.0, 6.7, 6.3, 6.1, 6.0, 4.3, 4.0, 2.8, 2.8, 2.4, 2.4, 2.2, 2.0, 2.0,
        1.9, 1.5, 1.0, 0.8, 0.15, 0.15, 0.1, 0.07,
    ];
    let mut rng = Rng::new(seed);
    let letters = Sampler::new(&FREQ);
    let len_w = [3.0, 15.0, 20.0, 18.0, 14.0, 11.0, 8.0, 5.0, 3.5, 2.5];
    let lens = Sampler::new(&len_w);
    let vocab: Vec<Vec<u8>> = (0..4000)
        .map(|_| {
            let l = lens.sample(&mut rng) + 1;
            (0..l).map(|_| LETTERS[letters.sample(&mut rng)]).collect()
        })
        .collect();
    let zipf = Sampler::new(&(1..=vocab.len()).map(|r| 1.0 / r as f64).collect::<Vec<_>>());
    let mut out = Vec::with_capacity(n + 16);
    let mut start = true;
    while out.len() < n {
        let w = &vocab[zipf.sample(&mut rng)];
        let at = out.len();
        out.extend_from_slice(w);
        if start {
            out[at] = out[at].to_ascii_uppercase();
            start = false;
        }
        let r = rng.below(100);
        if r < 6 {
            out.extend_from_slice(b". ");
            start = true;
        } else if r < 12 {
            out.extend_from_slice(b", ");
        } else if r < 13 {
            out.extend_from_slice(b".\n");
            start = true;
        } else {
            out.push(b' ');
        }
    }
    out.truncate(n);
    out
}
