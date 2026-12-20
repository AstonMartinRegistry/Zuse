//! Closest-hit ray/sphere queries in several data layouts.
//!
//! Inspired by Rattle's verified ray tracer (`examples/ray_tracer/fast/src/{balls,rays,tree,surfaces}.rt`):
//! eight ray/sphere tests run at once in branch-free `f32` lanes with a per-lane running minimum,
//! spheres can be stored as array-of-structs-of-arrays (AoSoA) rows of eight, and hot traversal
//! data (center, radius²) is kept apart from cold shading data.
//!
//! # Geometry shared by every variant
//!
//! * A [`Ray`] always has a finite origin and a unit direction (enforced by [`Ray::new`]); `t` is a
//!   distance.
//! * Closest-approach form (Rattle's `Balls::approach`):
//!   `a = c - o`, `b = a·d`, `q = a - d·b`, `h² = r² - q·q`, `h = √h²`, `t0 = b - h`, `t1 = b + h`.
//! * **Grazing cutoff** (Rattle's `is_deep`/`GRAZE` in `balls.rt`): a sphere can only be hit if
//!   `h² > GRAZE·r²` (computed in f32) with [`GRAZE`] `= 1/1024`, i.e. computed `h > r/32`. Rays passing within about
//!   `4.9e-4·r` of the silhouette are misses. NaN anywhere, exact tangents, `r = 0` and `r² = ∞`
//!   are misses.
//!
//! # Query modes
//!
//! * [`Scene::closest`] — **volume** semantics, Rattle's `Span::before`: `t = max(t0, 0)`, hit iff
//!   `t < t1`. A ray whose origin is inside (or rounds to inside) a sphere hits it at `t = 0`.
//!   Right for bounding volumes and camera rays; wrong for rays leaving a surface.
//! * [`Scene::closest_from`]`(ray, t_min)` — **surface** semantics: the smallest root strictly
//!   greater than `t_min` (`t = t0 > t_min ? t0 : t1`, hit iff `t > t_min` and `t0 < t1`). A ray
//!   starting inside a sphere hits its far wall.
//! * [`Scene::closest_from_excluding`]`(ray, t_min, Some(i))` — surface semantics, never reporting
//!   sphere `i`. **Use this for secondary rays leaving sphere `i` outward** (reflection, diffuse,
//!   shadow rays). `t_min` alone is *not* sufficient: a hit point computed in f32 lies up to the
//!   error bound below the surface, and a ray leaving at a shallow angle needs about
//!   `depth / (d·n)` to get out, which can exceed any fixed `t_min` (tests measured ~18 % self-hits
//!   for `d·n ∈ [1/32, 0.1]` from hit points 100·r away with `t_min = 1e-4·r`; 0 with exclusion).
//!   Do **not** exclude for rays transmitted *into* the sphere: they must hit its far wall; use
//!   `t_min` there.
//!
//! In all modes the nearest hit wins and an exact tie in `t` goes to the lowest sphere index.
//!
//! # Bit-identity
//!
//! Every variant performs the same IEEE operations in the same order, with no FMA (Rust never
//! contracts `a*b+c` on its own), so all variants return bit-identical `t` and identical
//! indices in every mode. Tests check this exactly.
//!
//! # Accuracy (contract, checked by an f64 oracle in `tests/common`)
//!
//! For a reported hit with exact half-chord `h`:
//!
//! `|t − t_exact| ≤ ε·(|c − o| + r)·(K1 + K2·r/h)`, `K1 = 8`, `K2 = 2`, `ε = f32::EPSILON`.
//!
//! The `r/h` term is the `1/(2h)` amplification of the rounding of `h²` near a tangent. The
//! grazing cutoff tests the *computed* `h²`, so every reported hit has computed `r/h ≤ 32`;
//! outside the graze band the exact `h` is then close to it and the bound is at most about
//! `72·ε·(|c − o| + r)`. Inside the graze band the exact `h` can be smaller (exact `r/h` up to
//! 38.9 was seen at 1000–5000 r); those hits fall under the graze-band exception. (Measured:
//! worst `k = 11.8`, at most 0.18 of the bound, over 20 000 near-tangent rays; a targeted
//! hill-climbing search found at most 0.25 of it.)
//!
//! **Valid range:** the contract holds when `r` and `|c − o|` lie roughly in `2^-60 … 2^60`
//! (≈ `1e-18 … 1e18`), so that `r²`, `|q|²` and `GRAZE·r²` are normal, finite f32 values
//! (tested at every power `2^-60 … 2^60`, step `2^10`). Below about `2^-63` they become
//! subnormal: `h²` loses relative precision and the cutoff underflows (at `r = 2^-70` most
//! head-on hits violate the bound; at `r ≤ 2^-80` every head-on ray misses). Above about `2^63`,
//! `r²` overflows to `∞` and the sphere is a documented miss. The relative cutoff makes the
//! contract scale-invariant only inside this range.
//!
//! Exceptions, all inherent to thresholds evaluated in f32:
//!
//! * **Graze band:** a sphere whose exact `h²` is within rounding distance of `GRAZE·r²` may be
//!   hit or missed.
//! * **Threshold flip:** if the exact entry root is within the bound of `t_min` (surface mode) or
//!   of 0 (volume mode), either root may be returned. E.g. the f32 `t0` rounds to `≤ t_min`
//!   while the exact one is `> t_min`, and surface mode returns the far wall.
//!
//! Relative error is large when the origin is very close to a large sphere (`gap ≲ ε·r`). The
//! "stable" form `t0 = (a·a − r²)/(b + h)` has the same `ε·r²` cancellation inside `a·a − r²`,
//! so it was not adopted; removing it needs extended precision.

#![allow(clippy::needless_range_loop)] // lane loops index several arrays in lockstep on purpose
#![allow(clippy::neg_cmp_op_on_partial_ord)] // `!(h2 >= 0.0)` deliberately treats NaN as a miss

pub mod avx2;
pub mod zbvh;
pub mod zray;

pub const LANES: usize = 8;

/// Largest scene size. Indices must stay below `u32::MAX` (the "no hit" sentinel) even after
/// padding to a multiple of [`LANES`], and below `i32::MAX` for the AVX2 epi32 lane counter.
pub const MAX_SPHERES: usize = i32::MAX as usize - LANES;

/// Internal "exclude nothing" value; never a valid index (indices are `< MAX_SPHERES`).
const NO_EXCLUDE: u32 = u32::MAX;

/// A ray with a finite origin and a unit-length direction.
///
/// Fields are private so the invariant cannot be broken from safe code:
///
/// ```compile_fail
/// let r = aosoa::Ray { origin: [0.0; 3], dir: [2.0, 0.0, 0.0] }; // private fields
/// ```
/// ```compile_fail
/// let mut r = aosoa::Ray::new([0.0; 3], [1.0, 0.0, 0.0]).unwrap();
/// r.origin[0] = f32::NAN; // private field
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    origin: [f32; 3],
    dir: [f32; 3],
}

impl Ray {
    /// Normalizes `dir`. Returns `None` if any component is non-finite or `dir` is zero.
    ///
    /// The norm is computed after scaling by the largest absolute component, so it neither
    /// overflows (`1e20`) nor underflows (`1e-25`, denormal squares).
    pub fn new(origin: [f32; 3], dir: [f32; 3]) -> Option<Ray> {
        if !origin.iter().chain(dir.iter()).all(|v| v.is_finite()) {
            return None;
        }
        let m = dir[0].abs().max(dir[1].abs()).max(dir[2].abs());
        if m == 0.0 {
            return None;
        }
        // The largest scaled component is exactly ±1, so the squared norm is in [1, 3].
        let s = [dir[0] / m, dir[1] / m, dir[2] / m];
        let len = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
        Some(Ray { origin, dir: [s[0] / len, s[1] / len, s[2] / len] })
    }
    pub fn origin(&self) -> [f32; 3] {
        self.origin
    }
    /// Unit length (within a few ulps).
    pub fn dir(&self) -> [f32; 3] {
        self.dir
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub t: f32,
    pub index: u32,
}

/// Cold data: only needed once the nearest hit is known. 32 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Shading {
    pub albedo: [f32; 3],
    pub emission: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
}

/// Input description and the baseline's array-of-structs element (48 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Sphere {
    pub center: [f32; 3],
    pub radius: f32,
    pub shading: Shading,
}

/// Common interface of every layout. Every index a query returns is `< len()`.
pub trait Scene {
    /// Panics if `spheres.len() > MAX_SPHERES`.
    fn build(spheres: &[Sphere]) -> Self
    where
        Self: Sized;
    /// Volume semantics (origin inside ⇒ hit at `t = 0`). See the crate docs.
    fn closest(&self, ray: &Ray) -> Option<Hit>;
    /// Surface semantics: nearest root strictly greater than `t_min`. NaN `t_min` never hits.
    /// For secondary rays prefer [`Scene::closest_from_excluding`] with the sphere the ray
    /// leaves: `t_min` alone does not reliably prevent self-hits (see the crate docs).
    fn closest_from(&self, ray: &Ray, t_min: f32) -> Option<Hit> {
        self.closest_from_excluding(ray, t_min, None)
    }
    /// As [`Scene::closest_from`], but sphere `exclude` (if any) is never reported. Use the
    /// index of the sphere a secondary ray starts on. An out-of-range index excludes nothing.
    fn closest_from_excluding(&self, ray: &Ray, t_min: f32, exclude: Option<u32>) -> Option<Hit>;
    fn shading(&self, index: u32) -> &Shading;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn name(&self) -> &'static str;
}

// ---------------------------------------------------------------- shared arithmetic

/// `(b, h²)` for one sphere. Every variant performs exactly these operations in this order.
#[inline(always)]
fn approach(o: &[f32; 3], d: &[f32; 3], cx: f32, cy: f32, cz: f32, r2: f32) -> (f32, f32) {
    let ax = cx - o[0];
    let ay = cy - o[1];
    let az = cz - o[2];
    let b = ax * d[0] + ay * d[1] + az * d[2];
    let qx = ax - d[0] * b;
    let qy = ay - d[1] * b;
    let qz = az - d[2] * b;
    let h2 = r2 - (qx * qx + qy * qy + qz * qz);
    (b, h2)
}

/// Grazing cutoff, relative to r² (Rattle's `GRAZE` in `balls.rt`, which is absolute there).
/// A lane counts only if the computed `h² > GRAZE · r²`, i.e. computed `h > r/32`: the ray passes at least
/// `r·(1 − √(1 − 1/1024)) ≈ 4.9e-4·r` inside the silhouette. Rays closer to tangent are misses.
/// This bounds the `1/h` amplification of rounding error (see the crate docs, "Accuracy") and
/// removes the grazing self-hits of secondary rays. A power of two, so `r2 * GRAZE` is exact
/// (barring underflow).
pub const GRAZE: f32 = 1.0 / 1024.0;

/// Candidate `t` and whether it is a valid hit (before comparing with the best so far and
/// before the exclusion test). `SURFACE = false`: volume mode (`t_min` ignored); `true`: surface.
#[inline(always)]
fn finish<const SURFACE: bool>(b: f32, h2: f32, r2: f32, t_min: f32) -> (f32, bool) {
    let deep = h2 > r2 * GRAZE; // false for NaN (padding, misses) and for r² = inf
    let h = h2.sqrt(); // NaN on a miss; every comparison below is then false
    let t0 = b - h;
    let t1 = b + h;
    if SURFACE {
        let t = if t0 > t_min { t0 } else { t1 };
        // `t0 < t1` also rejects roots that rounding merged (h below one ulp of b).
        (t, deep & (t > t_min) & (t0 < t1))
    } else {
        let t = if t0 > 0.0 { t0 } else { 0.0 };
        (t, deep & (t < t1))
    }
}

/// Scalar loop with an `h² < 0` early-out, over any per-sphere accessor.
#[inline(always)]
fn scalar_scan<const SURFACE: bool>(
    n: usize,
    ray: &Ray,
    t_min: f32,
    excl: u32,
    get: impl Fn(usize) -> (f32, f32, f32, f32),
) -> Option<Hit> {
    let mut best_t = f32::INFINITY;
    let mut best_i = u32::MAX;
    for i in 0..n {
        let (cx, cy, cz, r2) = get(i);
        let (b, h2) = approach(&ray.origin, &ray.dir, cx, cy, cz, r2);
        if !(h2 >= 0.0) {
            continue; // misses the sphere's line entirely
        }
        let (t, ok) = finish::<SURFACE>(b, h2, r2, t_min);
        if ok && i as u32 != excl && t < best_t {
            best_t = t;
            best_i = i as u32;
        }
    }
    (best_i != u32::MAX).then_some(Hit { t: best_t, index: best_i })
}

/// Branch-free update of the 8 per-lane running minima with spheres `base..base+8`.
/// Lane `l` only ever sees indices `≡ l (mod 8)` in increasing order, so a strict `<` keeps
/// the lowest index on ties.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn lanes<const SURFACE: bool>(
    cx: &[f32; LANES],
    cy: &[f32; LANES],
    cz: &[f32; LANES],
    r2: &[f32; LANES],
    o: &[f32; 3],
    d: &[f32; 3],
    t_min: f32,
    excl: u32,
    base: u32,
    best_t: &mut [f32; LANES],
    best_i: &mut [u32; LANES],
) {
    for l in 0..LANES {
        let (b, h2) = approach(o, d, cx[l], cy[l], cz[l], r2[l]);
        let (t, ok) = finish::<SURFACE>(b, h2, r2[l], t_min);
        let take = ok & (base + l as u32 != excl) & (t < best_t[l]);
        best_t[l] = if take { t } else { best_t[l] };
        best_i[l] = if take { base + l as u32 } else { best_i[l] };
    }
}

/// Does any lane pass the grazing cutoff `h² > GRAZE·r²`? A lane that fails it can never be
/// taken, so skipping a block with no such lane cannot change the result. (NaN lanes, incl.
/// padding, never count.)
#[inline(always)]
fn any_live(cx: &[f32; LANES], cy: &[f32; LANES], cz: &[f32; LANES], r2: &[f32; LANES], o: &[f32; 3], d: &[f32; 3]) -> bool {
    let mut live = [0u32; LANES];
    for l in 0..LANES {
        let (_, h2) = approach(o, d, cx[l], cy[l], cz[l], r2[l]);
        live[l] = (h2 > r2[l] * GRAZE) as u32;
    }
    live.iter().fold(0, |a, &x| a | x) != 0
}

/// Picks the nearest lane, lowest index on ties. `best_i[l] == u32::MAX` means no hit.
#[inline(always)]
fn reduce(best_t: &[f32; LANES], best_i: &[u32; LANES]) -> Option<Hit> {
    let mut t = f32::INFINITY;
    let mut idx = u32::MAX;
    for l in 0..LANES {
        if best_i[l] != u32::MAX && (best_t[l] < t || (best_t[l] == t && best_i[l] < idx)) {
            t = best_t[l];
            idx = best_i[l];
        }
    }
    (idx != u32::MAX).then_some(Hit { t, index: idx })
}

fn check_len(n: usize) {
    assert!(n <= MAX_SPHERES, "scene too large: {n} > {MAX_SPHERES}");
}

/// Implements `Scene` for a type with `fn query<const SURFACE: bool>(&self, &Ray, f32)`,
/// `fn cold(&self) -> &[Shading]` and `fn from_spheres(&[Sphere]) -> Self`.
macro_rules! impl_scene {
    ($ty:ty, $name:expr) => {
        impl Scene for $ty {
            fn build(spheres: &[Sphere]) -> Self {
                check_len(spheres.len());
                <$ty>::from_spheres(spheres)
            }
            fn closest(&self, ray: &Ray) -> Option<Hit> {
                self.query::<false>(ray, 0.0, NO_EXCLUDE)
            }
            fn closest_from_excluding(&self, ray: &Ray, t_min: f32, exclude: Option<u32>) -> Option<Hit> {
                self.query::<true>(ray, t_min, exclude.unwrap_or(NO_EXCLUDE))
            }
            fn shading(&self, index: u32) -> &Shading {
                &self.cold()[index as usize]
            }
            fn len(&self) -> usize {
                self.cold().len()
            }
            fn name(&self) -> &'static str {
                $name
            }
        }
    };
}

// ---------------------------------------------------------------- (1) baseline AoS

/// Baseline: idiomatic `Vec<Sphere>` (48 B, shading inline), scalar with early-outs.
pub struct AosScene {
    spheres: Vec<Sphere>,
}

impl AosScene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        AosScene { spheres: spheres.to_vec() }
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let sp = &self.spheres;
        scalar_scan::<S>(sp.len(), ray, t_min, excl, |i| {
            let s = &sp[i];
            (s.center[0], s.center[1], s.center[2], s.radius * s.radius)
        })
    }
}

impl Scene for AosScene {
    fn build(spheres: &[Sphere]) -> Self {
        check_len(spheres.len());
        AosScene::from_spheres(spheres)
    }
    fn closest(&self, ray: &Ray) -> Option<Hit> {
        self.query::<false>(ray, 0.0, NO_EXCLUDE)
    }
    fn closest_from_excluding(&self, ray: &Ray, t_min: f32, exclude: Option<u32>) -> Option<Hit> {
        self.query::<true>(ray, t_min, exclude.unwrap_or(NO_EXCLUDE))
    }
    fn shading(&self, index: u32) -> &Shading {
        &self.spheres[index as usize].shading
    }
    fn len(&self) -> usize {
        self.spheres.len()
    }
    fn name(&self) -> &'static str {
        "aos"
    }
}

// ---------------------------------------------------------------- (1b) AoS hot/cold, scalar

/// Tuned scalar baseline: 16-byte hot `[cx, cy, cz, r²]` AoS, shading split off.
pub struct AosHotScene {
    hot: Vec<[f32; 4]>,
    cold: Vec<Shading>,
}

fn hot_aos(spheres: &[Sphere]) -> Vec<[f32; 4]> {
    spheres.iter().map(|s| [s.center[0], s.center[1], s.center[2], s.radius * s.radius]).collect()
}

fn cold_of(spheres: &[Sphere]) -> Vec<Shading> {
    spheres.iter().map(|s| s.shading).collect()
}

impl AosHotScene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        AosHotScene { hot: hot_aos(spheres), cold: cold_of(spheres) }
    }
    fn cold(&self) -> &[Shading] {
        &self.cold
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let hot = &self.hot;
        scalar_scan::<S>(hot.len(), ray, t_min, excl, |i| {
            let s = hot[i];
            (s[0], s[1], s[2], s[3])
        })
    }
}
impl_scene!(AosHotScene, "aoshot");

// ---------------------------------------------------------------- (2) SoA hot/cold, scalar

/// Columns `cx, cy, cz, r²`, optionally padded to a multiple of 8 (padding: center 0, r² NaN).
fn columns(spheres: &[Sphere], pad: bool) -> [Vec<f32>; 4] {
    let n = if pad { spheres.len().div_ceil(LANES) * LANES } else { spheres.len() };
    let col = |f: &dyn Fn(&Sphere) -> f32, p: f32| {
        let mut v: Vec<f32> = spheres.iter().map(f).collect();
        v.resize(n, p);
        v
    };
    [
        col(&|s| s.center[0], 0.0),
        col(&|s| s.center[1], 0.0),
        col(&|s| s.center[2], 0.0),
        col(&|s| s.radius * s.radius, f32::NAN),
    ]
}

/// Scalar SoA (separate `Vec<f32>` columns), early-out like the baseline.
pub struct SoaScene {
    cols: [Vec<f32>; 4],
    cold: Vec<Shading>,
}

impl SoaScene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        SoaScene { cols: columns(spheres, false), cold: cold_of(spheres) }
    }
    fn cold(&self) -> &[Shading] {
        &self.cold
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let n = self.cold.len();
        let [cx, cy, cz, r2] = &self.cols;
        let (cx, cy, cz, r2) = (&cx[..n], &cy[..n], &cz[..n], &r2[..n]);
        scalar_scan::<S>(n, ray, t_min, excl, |i| (cx[i], cy[i], cz[i], r2[i]))
    }
}
impl_scene!(SoaScene, "soa");

// ---------------------------------------------------------------- (2b) SoA, 8-lane loop

/// Plain padded SoA `Vec<f32>` columns walked in chunks of 8 with the branch-free lane loop.
pub struct Soa8Scene {
    cols: [Vec<f32>; 4],
    cold: Vec<Shading>,
}

impl Soa8Scene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        Soa8Scene { cols: columns(spheres, true), cold: cold_of(spheres) }
    }
    fn cold(&self) -> &[Shading] {
        &self.cold
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let mut best_t = [f32::INFINITY; LANES];
        let mut best_i = [u32::MAX; LANES];
        let [cx, cy, cz, r2] = &self.cols;
        let chunks = cx
            .chunks_exact(LANES)
            .zip(cy.chunks_exact(LANES))
            .zip(cz.chunks_exact(LANES))
            .zip(r2.chunks_exact(LANES));
        for (k, (((cx, cy), cz), r2)) in chunks.enumerate() {
            // `chunks_exact` guarantees length 8, so these conversions cannot fail.
            fn a(c: &[f32]) -> &[f32; LANES] {
                c.try_into().unwrap()
            }
            lanes::<S>(a(cx), a(cy), a(cz), a(r2), &ray.origin, &ray.dir, t_min, excl, (k * LANES) as u32, &mut best_t, &mut best_i);
        }
        reduce(&best_t, &best_i)
    }
}
impl_scene!(Soa8Scene, "soa8");

// ---------------------------------------------------------------- (1c) AoS hot, 8-lane loop

/// Unchanged 16-byte hot AoS (padded to a multiple of 8) walked with the branch-free lane loop.
pub struct AosHot8Scene {
    hot: Vec<[f32; 4]>,
    cold: Vec<Shading>,
}

impl AosHot8Scene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        let mut hot = hot_aos(spheres);
        hot.resize(spheres.len().div_ceil(LANES) * LANES, [0.0, 0.0, 0.0, f32::NAN]);
        AosHot8Scene { hot, cold: cold_of(spheres) }
    }
    fn cold(&self) -> &[Shading] {
        &self.cold
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let mut best_t = [f32::INFINITY; LANES];
        let mut best_i = [u32::MAX; LANES];
        for (k, c) in self.hot.chunks_exact(LANES).enumerate() {
            let mut p = [[0f32; LANES]; 4];
            for l in 0..LANES {
                for j in 0..4 {
                    p[j][l] = c[l][j];
                }
            }
            lanes::<S>(&p[0], &p[1], &p[2], &p[3], &ray.origin, &ray.dir, t_min, excl, (k * LANES) as u32, &mut best_t, &mut best_i);
        }
        reduce(&best_t, &best_i)
    }
}
impl_scene!(AosHot8Scene, "aoshot8");

// ---------------------------------------------------------------- (3) AoSoA blocks of 8

/// Eight spheres, one plane per coordinate (Rattle's `[Plane; 4]` ball rows). 128 bytes,
/// aligned to 32 so a plane is one aligned AVX load and a block is two cache lines.
#[derive(Clone, Copy, Debug)]
#[repr(C, align(32))]
pub struct Block {
    pub cx: [f32; LANES],
    pub cy: [f32; LANES],
    pub cz: [f32; LANES],
    /// Radius squared. Padding lanes hold NaN, which makes every test in that lane fail.
    pub r2: [f32; LANES],
}

impl Block {
    pub const PADDING: Block = Block { cx: [0.0; LANES], cy: [0.0; LANES], cz: [0.0; LANES], r2: [f32::NAN; LANES] };
}

fn build_blocks(spheres: &[Sphere]) -> Vec<Block> {
    check_len(spheres.len());
    let mut blocks = vec![Block::PADDING; spheres.len().div_ceil(LANES)];
    for (i, s) in spheres.iter().enumerate() {
        let (b, l) = (i / LANES, i % LANES);
        blocks[b].cx[l] = s.center[0];
        blocks[b].cy[l] = s.center[1];
        blocks[b].cz[l] = s.center[2];
        // A NaN radius is indistinguishable from padding; it is a miss either way.
        blocks[b].r2[l] = s.radius * s.radius;
    }
    blocks
}

/// AoSoA scene. Fields are private, so the invariants "`blocks.len() == ceil(len / 8)`" and
/// "every lane at index >= len is padding (r² = NaN)" cannot be broken from safe code:
///
/// ```compile_fail
/// let mut s = <aosoa::AosoaScene as aosoa::Scene>::build(&[]);
/// s.blocks.push(aosoa::Block::PADDING); // private field
/// ```
/// ```compile_fail
/// let mut s = <aosoa::Avx2Scene as aosoa::Scene>::build(&[]);
/// s.inner.blocks[0].r2[3] = 4.0; // private field
/// ```
pub struct AosoaScene {
    blocks: Vec<Block>,
    cold: Vec<Shading>,
}

impl AosoaScene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        AosoaScene { blocks: build_blocks(spheres), cold: cold_of(spheres) }
    }
    fn cold(&self) -> &[Shading] {
        &self.cold
    }
    /// Read-only view of the hot blocks (for inspection and tests).
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let mut best_t = [f32::INFINITY; LANES];
        let mut best_i = [u32::MAX; LANES];
        for (k, b) in self.blocks.iter().enumerate() {
            lanes::<S>(&b.cx, &b.cy, &b.cz, &b.r2, &ray.origin, &ray.dir, t_min, excl, (k * LANES) as u32, &mut best_t, &mut best_i);
        }
        reduce(&best_t, &best_i)
    }
    /// As `query`, plus a per-block early-out: a block whose eight `h²` are all negative or NaN
    /// cannot change the result, so the square roots and updates are skipped.
    #[inline]
    fn query_cull<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let (o, d) = (&ray.origin, &ray.dir);
        let mut best_t = [f32::INFINITY; LANES];
        let mut best_i = [u32::MAX; LANES];
        for (k, b) in self.blocks.iter().enumerate() {
            if any_live(&b.cx, &b.cy, &b.cz, &b.r2, o, d) {
                lanes::<S>(&b.cx, &b.cy, &b.cz, &b.r2, o, d, t_min, excl, (k * LANES) as u32, &mut best_t, &mut best_i);
            }
        }
        reduce(&best_t, &best_i)
    }
}
impl_scene!(AosoaScene, "aosoa");

/// [`AosoaScene`] with the portable per-block early-out.
pub struct AosoaCullScene(AosoaScene);

impl AosoaCullScene {
    fn from_spheres(spheres: &[Sphere]) -> Self {
        AosoaCullScene(AosoaScene::from_spheres(spheres))
    }
    fn cold(&self) -> &[Shading] {
        self.0.cold()
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        self.0.query_cull::<S>(ray, t_min, excl)
    }
}
impl_scene!(AosoaCullScene, "aosoacull");

// ---------------------------------------------------------------- (4) explicit AVX2

/// AoSoA layout dispatched at runtime to explicit AVX2 intrinsics when available, falling back
/// to the portable lane loop otherwise. `CULL` adds the per-block early-out.
pub struct Avx2Generic<const CULL: bool> {
    inner: AosoaScene,
    /// Set only from runtime CPU detection; private so safe code cannot forge it.
    has_avx2: bool,
}

pub type Avx2Scene = Avx2Generic<false>;
pub type Avx2CullScene = Avx2Generic<true>;

impl<const CULL: bool> Avx2Generic<CULL> {
    pub fn avx2_available() -> bool {
        avx2::available()
    }
    #[inline]
    fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        if self.has_avx2 {
            // SAFETY: `has_avx2` is private and set only from runtime CPU feature detection;
            // `inner.blocks` is private and was built by `build_blocks` (len <= MAX_SPHERES).
            unsafe { avx2::closest::<CULL, S>(&self.inner.blocks, &ray.origin, &ray.dir, t_min, excl) }
        } else if CULL {
            self.inner.query_cull::<S>(ray, t_min, excl)
        } else {
            self.inner.query::<S>(ray, t_min, excl)
        }
    }
}

impl<const CULL: bool> Scene for Avx2Generic<CULL> {
    fn build(spheres: &[Sphere]) -> Self {
        check_len(spheres.len());
        Avx2Generic { inner: AosoaScene::from_spheres(spheres), has_avx2: avx2::available() }
    }
    fn closest(&self, ray: &Ray) -> Option<Hit> {
        self.query::<false>(ray, 0.0, NO_EXCLUDE)
    }
    fn closest_from_excluding(&self, ray: &Ray, t_min: f32, exclude: Option<u32>) -> Option<Hit> {
        self.query::<true>(ray, t_min, exclude.unwrap_or(NO_EXCLUDE))
    }
    fn shading(&self, index: u32) -> &Shading {
        self.inner.shading(index)
    }
    fn len(&self) -> usize {
        self.inner.len()
    }
    fn name(&self) -> &'static str {
        match (CULL, self.has_avx2) {
            (false, true) => "avx2",
            (false, false) => "avx2-fallback",
            (true, true) => "avx2cull",
            (true, false) => "avx2cull-fallback",
        }
    }
}

// ---------------------------------------------------------------- helpers shared by tests and bench

/// Tiny xorshift64* PRNG.
#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniform in [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
}

/// Random spheres in a cube of half-side `extent`, radius scaled so a ray hits a handful of them.
pub fn random_spheres(rng: &mut Rng, n: usize, extent: f32) -> Vec<Sphere> {
    let rmax = extent * 0.8 / (n.max(1) as f32).cbrt();
    (0..n)
        .map(|_| Sphere {
            center: [rng.range(-extent, extent), rng.range(-extent, extent), rng.range(-extent, extent)],
            radius: rng.range(0.1 * rmax, rmax),
            shading: Shading {
                albedo: [rng.f32(), rng.f32(), rng.f32()],
                emission: [0.0; 3],
                roughness: rng.f32(),
                metallic: rng.f32(),
            },
        })
        .collect()
}

/// Origin uniform in a cube of half-side `extent`, aimed at a random point of the central
/// cube of half-side `extent / 2`.
pub fn random_ray(rng: &mut Rng, extent: f32) -> Ray {
    loop {
        let o = [rng.range(-extent, extent), rng.range(-extent, extent), rng.range(-extent, extent)];
        let h = 0.5 * extent;
        let p = [rng.range(-h, h), rng.range(-h, h), rng.range(-h, h)];
        let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
        if let Some(r) = Ray::new(o, d) {
            return r;
        }
    }
}
