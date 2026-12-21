//! zray candidate (OUR CODE): implicit 8-wide BVH over Morton-sorted AoSoA leaf blocks.
//!
//! * Spheres that can never be hit (non-finite centre, `r*r` not finite or not > 0) are dropped.
//! * The rest are Morton-sorted (radix sort, 10 bits/axis), packed into `Block`s of 8 in that
//!   order (original index kept per lane), and an implicit 8-ary tree of child boxes is built
//!   bottom-up (node j of a level covers children 8j..8j+8 of the level below). No topology.
//! * Leaves run exactly the baseline per-sphere arithmetic (`approach` + `finish`), so `t` is
//!   bit-identical; ties go to the lowest original index, as in the baseline.
//! * Box tests are conservative: every box is grown by a per-ray pad
//!   `PAD_K·ε·(|o| + S)` (S = max |c| + r over the scene), which exceeds the f32 error of the
//!   leaf arithmetic (see NOTES "Accuracy": errors are O(ε(|a| + r)) and |a| ≤ |o| + |c|).
use crate::{approach, finish, reduce, Block, Hit, Ray, Sphere, LANES};


/// Optional traversal counters (build with RUSTFLAGS="--cfg zstats"); no-ops otherwise.
#[cfg(zstats)]
pub mod stats {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static C: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
    #[inline(always)]
    pub fn add(i: usize, v: u64) { C[i].fetch_add(v, Relaxed); }
}
pub fn stats_reset() {
    #[cfg(zstats)]
    for c in &stats::C { c.store(0, std::sync::atomic::Ordering::Relaxed); }
}
pub fn stats_print(_rays: usize) {
    #[cfg(zstats)]
    {
        let names = ["inner_nodes", "leaf_nodes", "blocks", "inner_hit_children", "pops", "pops_culled", "multi_hit_inner", "s7"];
        let v: Vec<String> = stats::C.iter().zip(names).map(|(c, n)| format!("{n}={:.3}", c.load(std::sync::atomic::Ordering::Relaxed) as f64 / _rays as f64)).collect();
        println!("STATS per ray: {}", v.join(" "));
    }
}

/// Scenes up to this size are scanned linearly (no sort, no tree).
pub const BRUTE_MAX: usize = 64;
const PAD_K: f32 = 128.0;

#[derive(Clone, Copy)]
#[repr(C, align(32))]
struct Node8 {
    lo: [[f32; 8]; 3],
    hi: [[f32; 8]; 3],
}
const EMPTY: Node8 = Node8 { lo: [[0.0; 8]; 3], hi: [[0.0; 8]; 3] };

pub struct Bvh {
    blocks: Vec<Block>,
    ids: Vec<[u32; 8]>,
    /// levels[0][j]: boxes of blocks 8j..8j+8; levels[k][j]: boxes of levels[k-1] nodes 8j..8j+8.
    levels: Vec<Vec<Node8>>,
    /// counts[k] = number of valid children addressed by levels[k] (counts[0] = blocks.len()).
    counts: Vec<usize>,
    scale: f32,
    brute: bool,
}

#[inline(always)]
fn hittable(s: &Sphere) -> bool {
    let r2 = s.radius * s.radius;
    s.center.iter().all(|c| c.is_finite()) && r2.is_finite() && r2 > 0.0
}

const fn scatter_bits(v: u32) -> u32 {
    let mut x = v & 0x3ff;
    x = (x | (x << 16)) & 0x030000FF;
    x = (x | (x << 8)) & 0x0300F00F;
    x = (x | (x << 4)) & 0x030C30C3;
    x = (x | (x << 2)) & 0x09249249;
    x
}

#[inline(always)]
fn spread10(v: u32) -> u32 {
    static LUT: [u32; 1024] = {
        let mut t = [0; 1024];
        let mut i = 0;
        while i < t.len() {
            t[i] = scatter_bits(i as u32);
            i += 1;
        }
        t
    };
    LUT[(v & 1023) as usize]
}

/// LSD radix sort of `key<<32 | idx` on the 30 key bits (3 passes of 10 bits). Stable.
fn radix_sort(a: &mut Vec<u64>) {
    let mut b = vec![0u64; a.len()];
    for pass in 0..3 {
        let shift = 32 + 10 * pass;
        let mut cnt = [0u32; 1024];
        for &x in a.iter() {
            cnt[((x >> shift) & 1023) as usize] += 1;
        }
        let mut sum = 0u32;
        for c in cnt.iter_mut() {
            let t = *c;
            *c = sum;
            sum += t;
        }
        for &x in a.iter() {
            let k = ((x >> shift) & 1023) as usize;
            b[cnt[k] as usize] = x;
            cnt[k] += 1;
        }
        std::mem::swap(a, &mut b);
    }
}

/// Split `items` into consecutive chunks of `cap` items (last one partial), each spatially compact,
/// then recurse into every chunk with cap/8 (down to blocks of 8).
fn kd_split(items: &mut [([f32; 3], u32)], cap: usize) {
    let n = items.len();
    if n <= cap {
        if cap > 8 {
            kd_split(items, cap / 8);
        }
        return;
    }
    let chunks = n.div_ceil(cap);
    let left = chunks.div_ceil(2) * cap;
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for it in items.iter() {
        for k in 0..3 {
            lo[k] = lo[k].min(it.0[k]);
            hi[k] = hi[k].max(it.0[k]);
        }
    }
    let ext = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let ax = if ext[0] >= ext[1] && ext[0] >= ext[2] { 0 } else if ext[1] >= ext[2] { 1 } else { 2 };
    items.select_nth_unstable_by(left, |a, b| a.0[ax].total_cmp(&b.0[ax]));
    let (l, r) = items.split_at_mut(left);
    kd_split(l, cap);
    kd_split(r, cap);
}

/// Expected number of queries per build above which the kd-ordered build pays for itself.
/// Measured crossover (zray3, 512..1M spheres, uniform + clustered, coherent/incoherent volume and
/// surface rays): extra kd build time / per-query saving = 0.36..1.2 rays per sphere at n = 512,
/// 0.19..0.71 at 4096, 0.11..0.37 at 32k, 0.07..0.26 at 256k, 0.04..0.16 at 1M. The fit through
/// the middle of each band is 2.05 * n^-0.225 rays per sphere, i.e. 2.05 * n^0.775 queries.
/// Never for brute-force scenes (n <= BRUTE_MAX).
#[inline]
pub fn kd_threshold(n: usize) -> usize {
    if n <= BRUTE_MAX { usize::MAX } else { (2.05 * (n as f64).powf(0.775)).ceil() as usize }
}

/// Adaptive structure for an unknown number of queries (ski rental): answer with the cheap
/// Morton build first, and rebuild with kd ordering once `kd_threshold(n)` queries have been
/// answered. Worst case ~ (Morton build + kd build) vs the better of the two; answers identical.
pub struct AdaptiveBvh<'a> {
    sp: &'a [Sphere],
    bvh: Bvh,
    left: usize,
}
impl<'a> AdaptiveBvh<'a> {
    pub fn new(sp: &'a [Sphere]) -> Self {
        AdaptiveBvh { sp, bvh: Bvh::build(sp), left: kd_threshold(sp.len()) }
    }
    #[inline]
    pub fn query<const S: bool>(&mut self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        if self.left == 0 {
            self.bvh = Bvh::build_opt(self.sp, true);
            self.left = usize::MAX;
        } else if self.left != usize::MAX {
            self.left -= 1;
        }
        self.bvh.query::<S>(ray, t_min, excl)
    }
}

fn block_box(b: &Block, valid: usize) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for l in 0..valid {
        let r = b.r2[l].sqrt();
        let c = [b.cx[l], b.cy[l], b.cz[l]];
        for k in 0..3 {
            lo[k] = lo[k].min(c[k] - r);
            hi[k] = hi[k].max(c[k] + r);
        }
    }
    (lo, hi)
}

impl Bvh {
    pub fn build(sp: &[Sphere]) -> Bvh {
        Self::build_opt(sp, false)
    }

    /// Build the structure that minimises build + query time for about `expected_queries` queries:
    /// the kd-ordered build costs ~2-3x the Morton build but makes each query ~2x cheaper, so it is
    /// chosen only when `expected_queries >= kd_threshold(n)`. Answers are identical either way
    /// (leaf arithmetic and tie-breaking do not depend on the order of spheres).
    pub fn build_for(sp: &[Sphere], expected_queries: usize) -> Bvh {
        Self::build_opt(sp, expected_queries >= kd_threshold(sp.len()))
    }

    /// `kd = true`: after the Morton sort, reorder spheres by recursive count-median splits on the
    /// longest centroid axis, aligned to the implicit tree's subtree capacities (8, 64, 512, ...),
    /// so every implicit node is a compact spatial cell. O(n log n), better boxes than plain Morton.
    pub fn build_opt(sp: &[Sphere], kd: bool) -> Bvh {
        crate::check_len(sp.len());
        let n = sp.len();
        let mut scale = 0f32;
        if n <= BRUTE_MAX {
            let mut blocks = vec![Block::PADDING; n.div_ceil(LANES)];
            let mut ids = vec![[u32::MAX; 8]; blocks.len()];
            for (i, s) in sp.iter().enumerate() {
                let (b, l) = (i / LANES, i % LANES);
                blocks[b].cx[l] = s.center[0];
                blocks[b].cy[l] = s.center[1];
                blocks[b].cz[l] = s.center[2];
                blocks[b].r2[l] = s.radius * s.radius;
                ids[b][l] = i as u32;
            }
            return Bvh { blocks, ids, levels: Vec::new(), counts: Vec::new(), scale, brute: true };
        }
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        let mut keys: Vec<u64> = Vec::with_capacity(n);
        for s in sp {
            if hittable(s) {
                for k in 0..3 {
                    lo[k] = lo[k].min(s.center[k]);
                    hi[k] = hi[k].max(s.center[k]);
                }
            }
        }
        let ext: Vec<f32> = (0..3).map(|k| if hi[k] > lo[k] { 1023.99 / (hi[k] - lo[k]) } else { 0.0 }).collect();
        for (i, s) in sp.iter().enumerate() {
            if !hittable(s) {
                continue;
            }
            let q = |k: usize| (((s.center[k] - lo[k]) * ext[k]) as u32).min(1023);
            let m = spread10(q(0)) | (spread10(q(1)) << 1) | (spread10(q(2)) << 2);
            keys.push(((m as u64) << 32) | i as u64);
            let c = s.center;
            let mag = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() + s.radius.abs();
            scale = scale.max(mag);
        }
        if kd && keys.len() > 64 {
            // kd order does not depend on the Morton order: skip the radix sort entirely.
            let mut items: Vec<([f32; 3], u32)> = keys.iter().map(|&k| (sp[(k & 0xffff_ffff) as usize].center, k as u32)).collect();
            let mut cap = 8usize;
            while cap * 8 < items.len() {
                cap *= 8;
            }
            kd_split(&mut items, cap);
            for (k, it) in keys.iter_mut().zip(&items) {
                *k = it.1 as u64;
            }
        } else {
            radix_sort(&mut keys);
        }
        let m = keys.len();
        let nb = m.div_ceil(LANES).max(1);
        let mut blocks = vec![Block::PADDING; nb];
        let mut ids = vec![[u32::MAX; 8]; nb];
        for (slot, &k) in keys.iter().enumerate() {
            let i = (k & 0xffff_ffff) as usize;
            let s = &sp[i];
            let (b, l) = (slot / LANES, slot % LANES);
            blocks[b].cx[l] = s.center[0];
            blocks[b].cy[l] = s.center[1];
            blocks[b].cz[l] = s.center[2];
            blocks[b].r2[l] = s.radius * s.radius;
            ids[b][l] = i as u32;
        }
        let mut levels: Vec<Vec<Node8>> = Vec::new();
        let mut counts: Vec<usize> = Vec::new();
        let mut cur: Vec<([f32; 3], [f32; 3])> =
            (0..nb).map(|b| block_box(&blocks[b], (m.saturating_sub(b * LANES)).min(LANES))).collect();
        loop {
            let nn = cur.len().div_ceil(8).max(1);
            let mut lvl = vec![EMPTY; nn];
            let mut up = Vec::with_capacity(nn);
            for j in 0..nn {
                let mut blo = [f32::INFINITY; 3];
                let mut bhi = [f32::NEG_INFINITY; 3];
                for l in 0..8 {
                    let c = 8 * j + l;
                    if c >= cur.len() {
                        break;
                    }
                    for k in 0..3 {
                        lvl[j].lo[k][l] = cur[c].0[k];
                        lvl[j].hi[k][l] = cur[c].1[k];
                        blo[k] = blo[k].min(cur[c].0[k]);
                        bhi[k] = bhi[k].max(cur[c].1[k]);
                    }
                }
                up.push((blo, bhi));
            }
            counts.push(cur.len());
            levels.push(lvl);
            if nn == 1 {
                break;
            }
            cur = up;
        }
        Bvh { blocks, ids, levels, counts, scale, brute: false }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn leaf<const S: bool>(&self, b: usize, o: &[f32; 3], d: &[f32; 3], t_min: f32, excl: u32, bt: &mut [f32; 8], bi: &mut [u32; 8]) {
        let blk = &self.blocks[b];
        let ids = &self.ids[b];
        for l in 0..LANES {
            let (bb, h2) = approach(o, d, blk.cx[l], blk.cy[l], blk.cz[l], blk.r2[l]);
            let (t, ok) = finish::<S>(bb, h2, blk.r2[l], t_min);
            let id = ids[l];
            let take = ok & (id != excl) & ((t < bt[l]) | ((t == bt[l]) & (id < bi[l])));
            bt[l] = if take { t } else { bt[l] };
            bi[l] = if take { id } else { bi[l] };
        }
    }

    /// Closest hit. On x86-64 builds with AVX-512VL enabled (target-cpu=native on the eval machine)
    /// this runs the SIMD kernel in `simd`, which performs the same per-sphere IEEE operations in the
    /// same order as `leaf`, so answers are bit-identical to the scalar path.
    #[inline]
    pub fn query<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512vl"))]
        {
            // SAFETY: the cfg guarantees the target features at compile time.
            return unsafe { simd::query::<S>(self, ray, t_min, excl) };
        }
        #[allow(unreachable_code)]
        self.query_scalar::<S>(ray, t_min, excl)
    }

    pub fn query_scalar<const S: bool>(&self, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let (o, d) = (&ray.origin, &ray.dir);
        let mut bt = [f32::INFINITY; 8];
        let mut bi = [u32::MAX; 8];
        if self.brute {
            for b in 0..self.blocks.len() {
                self.leaf::<S>(b, o, d, t_min, excl, &mut bt, &mut bi);
            }
            return reduce(&bt, &bi);
        }
        if S && t_min.is_nan() {
            return None;
        }
        let on = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt();
        let pad = PAD_K * f32::EPSILON * (on + self.scale);
        let inv = |x: f32| 1.0 / if x == 0.0 { 1e-35 } else { x };
        let inv = [inv(d[0]), inv(d[1]), inv(d[2])];
        let op = [o[0] + pad, o[1] + pad, o[2] + pad];
        let om = [o[0] - pad, o[1] - pad, o[2] - pad];
        let tlo = if S { t_min - pad } else { -pad };
        let mut best = f32::INFINITY;
        let mut stack = [(0u32, 0u32, 0f32); 128];
        let top = self.levels.len() - 1;
        stack[0] = (top as u32, 0, f32::NEG_INFINITY);
        let mut sp = 1usize;
        while sp > 0 {
            sp -= 1;
            let (lv, nd, tn0) = stack[sp];
            let thi = best + pad;
            if tn0 > thi {
                continue;
            }
            let (lv, nd) = (lv as usize, nd as usize);
            let node = &self.levels[lv][nd];
            let valid = (self.counts[lv] - 8 * nd).min(8);
            let mut tn = [0f32; 8];
            for l in 0..8 {
                let x0 = (node.lo[0][l] - op[0]) * inv[0];
                let x1 = (node.hi[0][l] - om[0]) * inv[0];
                let y0 = (node.lo[1][l] - op[1]) * inv[1];
                let y1 = (node.hi[1][l] - om[1]) * inv[1];
                let z0 = (node.lo[2][l] - op[2]) * inv[2];
                let z1 = (node.hi[2][l] - om[2]) * inv[2];
                let near = x0.min(x1).max(y0.min(y1)).max(z0.min(z1)).max(tlo);
                let far = x0.max(x1).min(y0.max(y1)).min(z0.max(z1)).min(thi);
                tn[l] = if near <= far { near } else { f32::INFINITY };
            }
            let mut hl = [(0f32, 0u32); 8];
            let mut nh = 0;
            for l in 0..valid {
                if tn[l] != f32::INFINITY {
                    let mut p = nh;
                    while p > 0 && hl[p - 1].0 > tn[l] {
                        hl[p] = hl[p - 1];
                        p -= 1;
                    }
                    hl[p] = (tn[l], l as u32);
                    nh += 1;
                }
            }
            if lv == 0 {
                for &(t, l) in &hl[..nh] {
                    if t > best + pad {
                        break;
                    }
                    self.leaf::<S>(8 * nd + l as usize, o, d, t_min, excl, &mut bt, &mut bi);
                    best = bt.iter().fold(f32::INFINITY, |a, &x| a.min(x));
                }
            } else {
                for &(t, l) in hl[..nh].iter().rev() {
                    stack[sp] = ((lv - 1) as u32, (8 * nd + l as usize) as u32, t);
                    sp += 1;
                }
            }
        }
        reduce(&bt, &bi)
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512vl"))]
mod simd {
    //! AVX-512VL (8 x f32 per op) traversal: vector slab test + hit mask, nearest child taken directly
    //! (no push/pop), remaining hits pushed far-to-near, leaf blocks tested 8 lanes at once with
    //! the running per-lane best kept in registers. Same per-sphere arithmetic as `Bvh::leaf`.
    use super::{Bvh, PAD_K};
    #[cfg(zstats)]
    use super::stats;
    #[cfg(zstats)]
    macro_rules! zs { ($i:expr, $v:expr) => { stats::add($i, $v as u64) }; }
    #[cfg(not(zstats))]
    macro_rules! zs { ($i:expr, $v:expr) => {}; }
    use crate::{reduce, Hit, Ray, GRAZE};
    use std::arch::x86_64::*;
    use std::mem::MaybeUninit;

    #[inline(always)]
    unsafe fn hmin(v: __m256) -> f32 {
        let x = _mm256_min_ps(v, _mm256_permute2f128_ps::<1>(v, v));
        let x = _mm256_min_ps(x, _mm256_shuffle_ps::<0b01_00_11_10>(x, x));
        let x = _mm256_min_ps(x, _mm256_shuffle_ps::<0b10_11_00_01>(x, x));
        _mm256_cvtss_f32(x)
    }

    pub(super) struct Ctx {
        ox: __m256,
        oy: __m256,
        oz: __m256,
        dx: __m256,
        dy: __m256,
        dz: __m256,
        tmin: __m256,
        excl: __m256i,
    }

    /// One block of 8 spheres: exactly `approach` + `finish` + the take rule of `Bvh::leaf`.
    #[inline(always)]
    unsafe fn leaf<const S: bool>(bvh: &Bvh, b: usize, c: &Ctx, bt: &mut __m256, bi: &mut __m256i) {
        let blk = bvh.blocks.get_unchecked(b);
        let cx = _mm256_load_ps(blk.cx.as_ptr());
        let cy = _mm256_load_ps(blk.cy.as_ptr());
        let cz = _mm256_load_ps(blk.cz.as_ptr());
        let r2 = _mm256_load_ps(blk.r2.as_ptr());
        let id = _mm256_loadu_si256(bvh.ids.get_unchecked(b).as_ptr() as *const __m256i);
        let ax = _mm256_sub_ps(cx, c.ox);
        let ay = _mm256_sub_ps(cy, c.oy);
        let az = _mm256_sub_ps(cz, c.oz);
        let bb = _mm256_add_ps(_mm256_add_ps(_mm256_mul_ps(ax, c.dx), _mm256_mul_ps(ay, c.dy)), _mm256_mul_ps(az, c.dz));
        let qx = _mm256_sub_ps(ax, _mm256_mul_ps(c.dx, bb));
        let qy = _mm256_sub_ps(ay, _mm256_mul_ps(c.dy, bb));
        let qz = _mm256_sub_ps(az, _mm256_mul_ps(c.dz, bb));
        let qq = _mm256_add_ps(_mm256_add_ps(_mm256_mul_ps(qx, qx), _mm256_mul_ps(qy, qy)), _mm256_mul_ps(qz, qz));
        let h2 = _mm256_sub_ps(r2, qq);
        let deep = _mm256_cmp_ps_mask::<_CMP_GT_OQ>(h2, _mm256_mul_ps(r2, _mm256_set1_ps(GRAZE)));
        let h = _mm256_sqrt_ps(h2);
        let t0 = _mm256_sub_ps(bb, h);
        let t1 = _mm256_add_ps(bb, h);
        let (t, ok) = if S {
            let gt = _mm256_cmp_ps_mask::<_CMP_GT_OQ>(t0, c.tmin);
            let t = _mm256_mask_blend_ps(gt, t1, t0);
            let ok = deep & _mm256_cmp_ps_mask::<_CMP_GT_OQ>(t, c.tmin) & _mm256_cmp_ps_mask::<_CMP_LT_OQ>(t0, t1);
            (t, ok)
        } else {
            let gt = _mm256_cmp_ps_mask::<_CMP_GT_OQ>(t0, _mm256_setzero_ps());
            let t = _mm256_maskz_mov_ps(gt, t0);
            let ok = deep & _mm256_cmp_ps_mask::<_CMP_LT_OQ>(t, t1);
            (t, ok)
        };
        let ok = ok & _mm256_cmpneq_epi32_mask(id, c.excl);
        let lt = _mm256_cmp_ps_mask::<_CMP_LT_OQ>(t, *bt);
        let eq = _mm256_cmp_ps_mask::<_CMP_EQ_OQ>(t, *bt) & _mm256_cmplt_epu32_mask(id, *bi);
        let take = ok & (lt | eq);
        *bt = _mm256_mask_blend_ps(take, *bt, t);
        *bi = _mm256_mask_blend_epi32(take, *bi, id);
    }

    #[inline(always)]
    unsafe fn finish(bt: __m256, bi: __m256i) -> Option<Hit> {
        let mut t = [0f32; 8];
        let mut i = [0u32; 8];
        _mm256_storeu_ps(t.as_mut_ptr(), bt);
        _mm256_storeu_si256(i.as_mut_ptr() as *mut __m256i, bi);
        reduce(&t, &i)
    }

    #[target_feature(enable = "avx512f,avx512vl,avx2")]
    pub unsafe fn query<const S: bool>(bvh: &Bvh, ray: &Ray, t_min: f32, excl: u32) -> Option<Hit> {
        let (o, d) = (&ray.origin, &ray.dir);
        let c = Ctx {
            ox: _mm256_set1_ps(o[0]),
            oy: _mm256_set1_ps(o[1]),
            oz: _mm256_set1_ps(o[2]),
            dx: _mm256_set1_ps(d[0]),
            dy: _mm256_set1_ps(d[1]),
            dz: _mm256_set1_ps(d[2]),
            tmin: _mm256_set1_ps(t_min),
            excl: _mm256_set1_epi32(excl as i32),
        };
        let mut bt = _mm256_set1_ps(f32::INFINITY);
        let mut bi = _mm256_set1_epi32(-1);
        if bvh.brute {
            for b in 0..bvh.blocks.len() {
                leaf::<S>(bvh, b, &c, &mut bt, &mut bi);
            }
            return finish(bt, bi);
        }
        if S && t_min.is_nan() {
            return None;
        }
        // same conservative pad as the scalar path
        let on = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt();
        let pad = PAD_K * f32::EPSILON * (on + bvh.scale);
        // |1/d| capped at 1e35 (finite, so no 0*inf NaN in the slab test); a smaller |inv| only widens slabs
        let inv = |x: f32| 1.0 / if x.abs() < 1e-35 { 1e-35f32.copysign(x) } else { x };
        let ix = _mm256_set1_ps(inv(d[0]));
        let iy = _mm256_set1_ps(inv(d[1]));
        let iz = _mm256_set1_ps(inv(d[2]));
        let opx = _mm256_set1_ps(o[0] + pad);
        let opy = _mm256_set1_ps(o[1] + pad);
        let opz = _mm256_set1_ps(o[2] + pad);
        let omx = _mm256_set1_ps(o[0] - pad);
        let omy = _mm256_set1_ps(o[1] - pad);
        let omz = _mm256_set1_ps(o[2] - pad);
        let tlo = _mm256_set1_ps(if S { t_min - pad } else { -pad });
        let inf = _mm256_set1_ps(f32::INFINITY);
        let mut best = f32::INFINITY;
        let mut stack: [MaybeUninit<(u32, u32, f32)>; 128] = [MaybeUninit::uninit(); 128];
        let mut sp = 0usize;
        let mut lv = bvh.levels.len() - 1;
        let mut nd = 0usize;
        'outer: loop {
            let node = bvh.levels.get_unchecked(lv).get_unchecked(nd);
            let thi = _mm256_set1_ps(best + pad);
            let x0 = _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(node.lo[0].as_ptr()), opx), ix);
            let x1 = _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(node.hi[0].as_ptr()), omx), ix);
            let y0 = _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(node.lo[1].as_ptr()), opy), iy);
            let y1 = _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(node.hi[1].as_ptr()), omy), iy);
            let z0 = _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(node.lo[2].as_ptr()), opz), iz);
            let z1 = _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(node.hi[2].as_ptr()), omz), iz);
            let near = _mm256_max_ps(_mm256_max_ps(_mm256_min_ps(x0, x1), _mm256_min_ps(y0, y1)), _mm256_max_ps(_mm256_min_ps(z0, z1), tlo));
            let far = _mm256_min_ps(_mm256_min_ps(_mm256_max_ps(x0, x1), _mm256_max_ps(y0, y1)), _mm256_min_ps(_mm256_max_ps(z0, z1), thi));
            zs!(if lv == 0 { 1 } else { 0 }, 1);
            let valid = (*bvh.counts.get_unchecked(lv) - 8 * nd).min(8);
            let vmask = (0xffu32 >> (8 - valid)) as u8;
            let mut m = _mm256_cmp_ps_mask::<_CMP_LE_OQ>(near, far) & vmask;
            let mut tn = _mm256_mask_blend_ps(m, inf, near);
            if lv == 0 {
                // leaf blocks, nearest first
                while m != 0 {
                    let tmin_ = hmin(tn);
                    if tmin_ > best + pad {
                        break;
                    }
                    let l = (_mm256_cmp_ps_mask::<_CMP_EQ_OQ>(tn, _mm256_set1_ps(tmin_)) & m).trailing_zeros();
                    m &= !(1u8 << l);
                    tn = _mm256_mask_blend_ps(1u8 << l, tn, inf);
                    zs!(2, 1);
                    leaf::<S>(bvh, 8 * nd + l as usize, &c, &mut bt, &mut bi);
                    best = hmin(bt);
                }
            } else if m != 0 {
                zs!(3, m.count_ones());
                if m & (m - 1) == 0 {
                    // single hit: descend directly
                    lv -= 1;
                    nd = 8 * nd + m.trailing_zeros() as usize;
                    continue 'outer;
                }
                // sort hit children by entry distance (k <= 8 selection steps)
                let k = m.count_ones() as usize;
                zs!(6, 1);
                let mut ord = [(0u32, 0f32); 8];
                for j in 0..k {
                    let tmin_ = hmin(tn);
                    let l = (_mm256_cmp_ps_mask::<_CMP_EQ_OQ>(tn, _mm256_set1_ps(tmin_)) & m).trailing_zeros();
                    m &= !(1u8 << l);
                    tn = _mm256_mask_blend_ps(1u8 << l, tn, inf);
                    *ord.get_unchecked_mut(j) = (l, tmin_);
                }
                for j in (1..k).rev() {
                    let (l, t) = *ord.get_unchecked(j);
                    stack.get_unchecked_mut(sp).write(((lv - 1) as u32, (8 * nd + l as usize) as u32, t));
                    sp += 1;
                }
                // descend into the nearest child directly
                lv -= 1;
                nd = 8 * nd + ord[0].0 as usize;
                continue 'outer;
            }
            // pop
            loop {
                if sp == 0 {
                    break 'outer;
                }
                sp -= 1;
                zs!(4, 1);
                let (l2, n2, t2) = stack.get_unchecked(sp).assume_init();
                if t2 > best + pad {
                    zs!(5, 1);
                    continue;
                }
                lv = l2 as usize;
                nd = n2 as usize;
                break;
            }
        }
        finish(bt, bi)
    }
}
