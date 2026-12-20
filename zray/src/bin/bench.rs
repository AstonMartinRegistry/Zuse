//! Closest-hit throughput for each layout (includes the reviewer's tuned baselines and dense
//! cases, formerly `examples/review_bench.rs`).
//!
//! stdout: `case,variant,median_ns,min_ns,iterations` — one line per (case, variant). One timed
//! repetition casts every ray in the batch once; `median_ns`/`min_ns` are per repetition and
//! `iterations` is the number of timed repetitions. Speedups and rays/s go to stderr.
//!
//! Cases: `nN` sparse brute force (rays from outside the cluster); `dense_nN` radii x4 and rays
//! starting inside the cluster (most blocks have a live lane, like a BVH leaf);
//! `surf_nN` surface mode (`closest_from`, t_min = 1e-3) on the dense scene.
//!
//! Usage: `cargo run --release -j1 --bin bench [-- --quick]`

use aosoa::*;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
enum Mode {
    Volume,
    Surface(f32),
}

fn run<S: Scene>(scene: &S, rays: &[Ray], mode: Mode) -> u64 {
    let mut acc = 0u64;
    for r in rays {
        let h = match mode {
            Mode::Volume => scene.closest(black_box(r)),
            Mode::Surface(tm) => scene.closest_from(black_box(r), black_box(tm)),
        };
        if let Some(h) = h {
            acc = acc.wrapping_add(h.index as u64).wrapping_add(h.t.to_bits() as u64);
        }
    }
    acc
}

fn bench<S: Scene>(case: &str, scene: &S, rays: &[Ray], mode: Mode, reps: usize, expect: u64) -> u128 {
    // Warmup, and check that every variant computes the same answers.
    assert_eq!(run(scene, rays, mode), expect, "{} disagrees with baseline", scene.name());
    let mut times: Vec<u128> = (0..reps)
        .map(|_| {
            let t = Instant::now();
            black_box(run(black_box(scene), rays, mode));
            t.elapsed().as_nanos()
        })
        .collect();
    times.sort_unstable();
    let (median, min) = (times[reps / 2], times[0]);
    println!("{case},{},{median},{min},{reps}", scene.name());
    median
}

fn main() {
    let quick = std::env::args().any(|a| a == "--quick");
    let (n_rays, reps) = if quick { (512, 11) } else { (4096, 21) };
    eprintln!("avx2 detected: {}  rays/case: {n_rays}  reps: {reps}", Avx2Scene::avx2_available());
    println!("case,variant,median_ns,min_ns,iterations");
    let cases: &[(usize, bool, bool)] = &[
        (8, false, false),
        (32, false, false),
        (64, false, false),
        (1024, false, false),
        (16384, false, false),
        (8, true, false),
        (32, true, false),
        (1024, true, false),
        (32, true, true),
        (1024, true, true),
    ];
    for &(n, dense, surface) in cases {
        let mut rng = Rng(0xC0FFEE ^ n as u64);
        let mut spheres = random_spheres(&mut rng, n, 10.0);
        if dense {
            for s in spheres.iter_mut() {
                s.radius *= 4.0;
            }
        }
        let rays: Vec<Ray> = (0..n_rays).map(|_| random_ray(&mut rng, if dense { 10.0 } else { 15.0 })).collect();
        let case = match (dense, surface) {
            (false, _) => format!("n{n}"),
            (true, false) => format!("dense_n{n}"),
            (true, true) => format!("surf_n{n}"),
        };
        let mode = if surface { Mode::Surface(1e-3) } else { Mode::Volume };
        let expect = run(&AosScene::build(&spheres), &rays, mode);
        let mut times: Vec<(&str, u128)> = Vec::new();
        macro_rules! b {
            ($($t:ty),*) => {$(
                let sc = <$t>::build(&spheres);
                times.push((sc.name(), bench(&case, &sc, &rays, mode, reps, expect)));
            )*};
        }
        b!(AosScene, AosHotScene, SoaScene, AosHot8Scene, Soa8Scene, AosoaScene, AosoaCullScene, Avx2Scene, Avx2CullScene);
        let (base, hot) = (times[0].1 as f64, times[1].1 as f64);
        let line: Vec<String> = times[1..]
            .iter()
            .map(|(name, t)| format!("{name} {:.2}x/{:.2}x", base / *t as f64, hot / *t as f64))
            .collect();
        eprintln!(
            "{case:>11}: aos {:.1} ns/ray | speedup vs aos/aoshot: {}",
            base / rays.len() as f64,
            line.join("  ")
        );
    }
}
