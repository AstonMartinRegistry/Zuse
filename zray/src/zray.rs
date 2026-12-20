//! zray candidate entry point (EDITABLE, OUR CODE). The EAT harness (`eat/harness`) calls only this:
//! `solve` must return, for every query, an answer that satisfies the frozen f64 oracle
//! (`eat/tests_frozen/common/mod.rs`). Total time = everything `solve` does (scene preparation
//! + all queries) is what is scored, single-threaded. `solve_mt` is scored separately.

use crate::zbvh::Bvh;
use crate::{Hit, NO_EXCLUDE, Ray, Sphere};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// `Scene::closest` semantics (t_min / exclude are ignored).
    Volume,
    /// `Scene::closest_from_excluding` semantics.
    Surface,
}

#[derive(Clone, Copy, Debug)]
pub struct Query {
    pub ray: Ray,
    pub t_min: f32,
    pub exclude: Option<u32>,
}

/// Answer every query against `spheres`. `out.len() == queries.len()`.
pub fn solve(spheres: &[Sphere], mode: Mode, queries: &[Query], out: &mut [Option<Hit>]) {
    // Morton build for few queries per sphere, kd-ordered build when the queries amortise it.
    let sc = Bvh::build_for(spheres, queries.len());
    match mode {
        Mode::Volume => {
            for (o, q) in out.iter_mut().zip(queries) {
                *o = sc.query::<false>(&q.ray, 0.0, NO_EXCLUDE);
            }
        }
        Mode::Surface => {
            for (o, q) in out.iter_mut().zip(queries) {
                *o = sc.query::<true>(&q.ray, q.t_min, q.exclude.unwrap_or(NO_EXCLUDE));
            }
        }
    }
}

/// Multi-threaded variant (reported separately, never part of the single-thread score).
pub fn solve_mt(spheres: &[Sphere], mode: Mode, queries: &[Query], out: &mut [Option<Hit>], _threads: usize) {
    solve(spheres, mode, queries, out)
}
