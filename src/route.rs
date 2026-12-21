//! Calibrate pure batch operations on the deployment CPU. Timing happens only
//! during construction. A route is bound to its operations and workload key.
use std::{hint::black_box, time::Instant};

/// Median of paired baseline time divided by candidate time.
#[derive(Clone, Copy, Debug)]
pub struct Measurement {
    pub speedup: f64,
    pub wins: usize,
    pub rounds: usize,
}

impl Measurement {
    fn passes(self) -> bool {
        self.rounds >= 6 && self.speedup >= 1.03 && self.wins * 4 >= self.rounds * 3
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Candidate,
    MissingConfirmation,
    DifferentWorkload,
    OutputMismatch,
    TimerResolution,
    Inconclusive,
}

/// Use the original operation for any workload outside the calibrated group.
/// Provide deterministic, side-effect-free operations with exact comparable
/// results. Include all setup costs that occur once per real batch.
pub struct Route<I: ?Sized, K, Classify, Base, Candidate> {
    classify: Classify,
    baseline: Base,
    candidate: Candidate,
    key: Option<K>,
    decision: Decision,
    samples: Vec<Measurement>,
    input: std::marker::PhantomData<fn(&I)>,
}

impl<I: Eq + ?Sized, K: Eq, Classify, Base, Candidate, O: Eq> Route<I, K, Classify, Base, Candidate>
where
    Classify: Fn(&I) -> Option<K>,
    Base: Fn(&I) -> O,
    Candidate: Fn(&I) -> O,
{
    /// Each sample must pass separately. Supply a representative batch, a
    /// different confirmation batch and any relevant adversarial batches.
    /// None from the classifier always means use the baseline.
    pub fn calibrate(
        classify: Classify,
        baseline: Base,
        candidate: Candidate,
        inputs: &[&I],
    ) -> Self {
        let mut route = Self {
            classify,
            baseline,
            candidate,
            key: None,
            decision: Decision::MissingConfirmation,
            samples: Vec::new(),
            input: std::marker::PhantomData,
        };
        if inputs.len() < 2 || inputs[0] == inputs[1] {
            return route;
        }
        route.key = (route.classify)(inputs[0]);
        if route.key.is_none() || inputs.iter().any(|x| (route.classify)(x) != route.key) {
            route.decision = Decision::DifferentWorkload;
            return route;
        }
        // Charge classification to the proposed path, including fallback work.
        let guarded = |x: &I| {
            if (route.classify)(x) == route.key {
                (route.candidate)(x)
            } else {
                (route.baseline)(x)
            }
        };
        for &input in inputs {
            match measure(&route.baseline, &guarded, input) {
                Ok(m) => route.samples.push(m),
                Err(reason) => {
                    route.decision = reason;
                    return route;
                }
            }
        }
        route.decision = if route.samples.iter().all(|m| m.passes()) {
            Decision::Candidate
        } else {
            Decision::Inconclusive
        };
        route
    }

    pub fn decision(&self) -> Decision {
        self.decision
    }
    pub fn measurements(&self) -> &[Measurement] {
        &self.samples
    }

    pub fn uses_candidate(&self, input: &I) -> bool {
        self.decision == Decision::Candidate && (self.classify)(input) == self.key
    }

    pub fn run(&self, input: &I) -> O {
        if self.uses_candidate(input) {
            (self.candidate)(input)
        } else {
            (self.baseline)(input)
        }
    }
}

fn timed<I: ?Sized, O>(f: &impl Fn(&I) -> O, x: &I, reps: usize) -> u128 {
    let start = Instant::now();
    for _ in 0..reps {
        drop(black_box(f(black_box(x))));
    }
    start.elapsed().as_nanos()
}

fn measure<I: ?Sized, O: Eq>(
    baseline: &impl Fn(&I) -> O,
    candidate: &impl Fn(&I) -> O,
    input: &I,
) -> Result<Measurement, Decision> {
    if baseline(input) != candidate(input) {
        return Err(Decision::OutputMismatch);
    }
    // Use the same repetition count for both. Bound setup for slow workloads.
    let mut reps = 1;
    loop {
        let a = timed(baseline, input, reps);
        let b = timed(candidate, input, reps);
        if a.min(b) >= 100_000 || a.max(b) >= 5_000_000 || reps >= 65536 {
            break;
        }
        reps *= 2;
    }
    let mut ratios = [0.0f64; 12];
    for (i, r) in ratios.iter_mut().enumerate() {
        let a = || timed(baseline, input, reps);
        let b = || timed(candidate, input, reps);
        let (x, y) = if i % 2 == 0 {
            (a(), b())
        } else {
            let y = b();
            (a(), y)
        };
        if x.min(y) < 1_000 {
            return Err(Decision::TimerResolution);
        }
        *r = x as f64 / y as f64;
    }
    ratios.sort_unstable_by(f64::total_cmp);
    Ok(Measurement {
        speedup: (ratios[5] + ratios[6]) / 2.0,
        wins: ratios.iter().filter(|&&r| r > 1.0).count(),
        rounds: ratios.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thresholds() {
        let pass = Measurement {
            speedup: 1.03,
            wins: 9,
            rounds: 12,
        };
        assert!(pass.passes());
        assert!(!Measurement {
            speedup: 1.0299,
            ..pass
        }
        .passes());
        assert!(!Measurement { wins: 8, ..pass }.passes());
    }
    #[test]
    fn fallback() {
        let make = |xs: &[&[u8]]| {
            Route::calibrate(
                |x: &[u8]| (!x.is_empty()).then_some(x.len()),
                |x: &[u8]| x.len(),
                |x: &[u8]| x.len() + 1,
                xs,
            )
        };
        assert_eq!(make(&[]).decision(), Decision::MissingConfirmation);
        assert_eq!(
            make(&[b"a", b"a"]).decision(),
            Decision::MissingConfirmation
        );
        assert_eq!(make(&[b"", b"a"]).decision(), Decision::DifferentWorkload);
        assert_eq!(make(&[b"a", b"ab"]).decision(), Decision::DifferentWorkload);
        let mut r = make(&[b"a", b"b"]);
        assert_eq!(r.decision(), Decision::OutputMismatch);
        assert_eq!(r.run(b"a"), 1);
        // Exercise dispatch independently of clock noise.
        r.decision = Decision::Candidate;
        assert_eq!(r.run(b"a"), 2);
        assert_eq!(r.run(b""), 0);
        assert_eq!(r.run(b"zz"), 2);
    }
}
