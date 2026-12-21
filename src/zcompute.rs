//! Row-major dense square matrices, scalar fused multiply-add semantics.
//! This is an experimental CPU kernel. Compare with optimized BLAS on your machine.

/// Compute A × B, overwriting every output element. Returns false without
/// writing on dimension overflow or if any slice length differs from n².
/// Each dot product uses left-to-right f64::mul_add, including for edge tiles.
pub fn square_f64(n: usize, a: &[f64], b: &[f64], out: &mut [f64]) -> bool {
    let Some(len) = n.checked_mul(n) else {
        return false;
    };
    if a.len() != len || b.len() != len || out.len() != len {
        return false;
    }
    for i in (0..n).step_by(4) {
        let rows = (n - i).min(4);
        for j in (0..n).step_by(8) {
            let cols = (n - j).min(8);
            let mut acc = [[0.0; 8]; 4];
            if rows == 4 && cols == 8 {
                for k in 0..n {
                    let rhs = &b[k * n + j..k * n + j + 8];
                    for r in 0..4 {
                        let x = a[(i + r) * n + k];
                        for c in 0..8 {
                            acc[r][c] = x.mul_add(rhs[c], acc[r][c]);
                        }
                    }
                }
            } else {
                for k in 0..n {
                    for r in 0..rows {
                        let x = a[(i + r) * n + k];
                        for c in 0..cols {
                            acc[r][c] = x.mul_add(b[k * n + j + c], acc[r][c]);
                        }
                    }
                }
            }
            for (r, row) in acc.iter().take(rows).enumerate() {
                let start = (i + r) * n + j;
                out[start..start + cols].copy_from_slice(&row[..cols]);
            }
        }
    }
    true
}
