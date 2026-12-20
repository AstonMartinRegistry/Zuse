//! Explicit AVX2 version of the AoSoA lane loop. Deliberately uses no FMA so its results are
//! bit-identical to the scalar variants (see crate docs). On targets other than x86_64,
//! [`available`] is always false and [`closest`] is an unreachable stub, so the crate still
//! compiles and every AVX2 scene uses the portable fallback.

use crate::{Block, Hit};
#[cfg(target_arch = "x86_64")]
use crate::{GRAZE, LANES, MAX_SPHERES};

pub fn available() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// Closest hit over `blocks`. `CULL`: skip blocks where no lane passes the grazing cutoff
/// `h² > GRAZE·r²` (results are identical: such a block cannot change the running minima).
/// `SURFACE`: surface semantics with `t_min`, else volume semantics (see crate docs). Index
/// `excl` is never reported (`u32::MAX` excludes nothing).
///
/// # Safety
/// The CPU must support AVX2 (check with [`available`]), and
/// `blocks.len() * 8 <= MAX_SPHERES + 8` so the i32 lane counter cannot wrap.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn closest<const CULL: bool, const SURFACE: bool>(
    blocks: &[Block],
    o: &[f32; 3],
    d: &[f32; 3],
    t_min: f32,
    excl: u32,
) -> Option<Hit> {
    use std::arch::x86_64::*;
    debug_assert!(available());
    debug_assert!(blocks.len() * LANES <= MAX_SPHERES + LANES);

    let ox = _mm256_set1_ps(o[0]);
    let oy = _mm256_set1_ps(o[1]);
    let oz = _mm256_set1_ps(o[2]);
    let dx = _mm256_set1_ps(d[0]);
    let dy = _mm256_set1_ps(d[1]);
    let dz = _mm256_set1_ps(d[2]);
    let zero = _mm256_setzero_ps();
    let tmin = _mm256_set1_ps(t_min);
    let graze = _mm256_set1_ps(GRAZE);
    let excl_v = _mm256_set1_epi32(excl as i32);
    let mut best_t = _mm256_set1_ps(f32::INFINITY);
    let mut best_i = _mm256_set1_epi32(-1); // u32::MAX
    let mut idx = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
    let step = _mm256_set1_epi32(LANES as i32);

    for blk in blocks {
        // SAFETY: `Block` is `repr(C, align(32))` and each plane is `[f32; 8]` at offset
        // 0/32/64/96, so every pointer below is 32-byte aligned and points to 8 initialized
        // f32s that live as long as `blocks`.
        let (cx, cy, cz, r2) = unsafe {
            debug_assert!((blk.cx.as_ptr() as usize).is_multiple_of(32));
            debug_assert!((blk.r2.as_ptr() as usize).is_multiple_of(32));
            (
                _mm256_load_ps(blk.cx.as_ptr()),
                _mm256_load_ps(blk.cy.as_ptr()),
                _mm256_load_ps(blk.cz.as_ptr()),
                _mm256_load_ps(blk.r2.as_ptr()),
            )
        };
        let ax = _mm256_sub_ps(cx, ox);
        let ay = _mm256_sub_ps(cy, oy);
        let az = _mm256_sub_ps(cz, oz);
        let b = _mm256_add_ps(_mm256_add_ps(_mm256_mul_ps(ax, dx), _mm256_mul_ps(ay, dy)), _mm256_mul_ps(az, dz));
        let qx = _mm256_sub_ps(ax, _mm256_mul_ps(dx, b));
        let qy = _mm256_sub_ps(ay, _mm256_mul_ps(dy, b));
        let qz = _mm256_sub_ps(az, _mm256_mul_ps(dz, b));
        let qq = _mm256_add_ps(_mm256_add_ps(_mm256_mul_ps(qx, qx), _mm256_mul_ps(qy, qy)), _mm256_mul_ps(qz, qz));
        let h2 = _mm256_sub_ps(r2, qq);
        // `h2 > r2 * GRAZE`; `_CMP_GT_OQ` is false for NaN (padding, misses).
        let deep = _mm256_cmp_ps::<_CMP_GT_OQ>(h2, _mm256_mul_ps(r2, graze));
        if CULL {
            // A block with no deep lane cannot change the running minima.
            if _mm256_movemask_ps(deep) == 0 {
                idx = _mm256_add_epi32(idx, step);
                continue;
            }
        }
        let h = _mm256_sqrt_ps(h2);
        let t0 = _mm256_sub_ps(b, h);
        let t1 = _mm256_add_ps(b, h);
        // All compares are ordered non-signalling: false on NaN, like Rust's `<` / `>`.
        let (t, ok) = if SURFACE {
            // `if t0 > t_min { t0 } else { t1 }`, then `deep && t > t_min && t0 < t1`.
            let t = _mm256_blendv_ps(t1, t0, _mm256_cmp_ps::<_CMP_GT_OQ>(t0, tmin));
            let ok = _mm256_and_ps(_mm256_cmp_ps::<_CMP_GT_OQ>(t, tmin), _mm256_cmp_ps::<_CMP_LT_OQ>(t0, t1));
            (t, _mm256_and_ps(deep, ok))
        } else {
            // maxps returns its second operand if either is NaN or both are zero: same as
            // `if t0 > 0.0 { t0 } else { 0.0 }`.
            let t = _mm256_max_ps(t0, zero);
            (t, _mm256_and_ps(deep, _mm256_cmp_ps::<_CMP_LT_OQ>(t, t1)))
        };
        // Drop the excluded index: andnot(idx == excl, ...).
        let is_excl = _mm256_castsi256_ps(_mm256_cmpeq_epi32(idx, excl_v));
        let take = _mm256_andnot_ps(is_excl, _mm256_and_ps(ok, _mm256_cmp_ps::<_CMP_LT_OQ>(t, best_t)));
        best_t = _mm256_blendv_ps(best_t, t, take);
        best_i = _mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(best_i), _mm256_castsi256_ps(idx), take));
        idx = _mm256_add_epi32(idx, step);
    }

    let mut ts = [0f32; LANES];
    let mut is = [0u32; LANES];
    // SAFETY: both arrays are 32 bytes; unaligned stores have no alignment requirement.
    unsafe {
        _mm256_storeu_ps(ts.as_mut_ptr(), best_t);
        _mm256_storeu_si256(is.as_mut_ptr() as *mut __m256i, best_i);
    }
    crate::reduce(&ts, &is)
}

/// Stub for targets without AVX2 intrinsics.
///
/// # Safety
/// Never call it: [`available`] is always false off x86_64, and callers only call `closest`
/// after `available()` returned true.
#[cfg(not(target_arch = "x86_64"))]
pub unsafe fn closest<const CULL: bool, const SURFACE: bool>(
    _blocks: &[Block],
    _o: &[f32; 3],
    _d: &[f32; 3],
    _t_min: f32,
    _excl: u32,
) -> Option<Hit> {
    unreachable!("AVX2 kernel called on a non-x86_64 target")
}
