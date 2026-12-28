//! Fixed-point integer LUTs for APCA-W3 and Machado OKLab (`<= 4_096 B` ROM, zero runtime floats).
//!
//! Prepared for Wave 3 Shulni graduation (`wave3/pn_core/src/theme.sn`).

#![forbid(unsafe_code)]

const Q16: u64 = 1 << 16;
const Q24: u64 = 1 << 24;
const Q24_I128: i128 = 1 << 24;

/// Machado (2009) severity `1.0` CVD simulation selector.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CvdKind {
    Protan = 0,
    Deutan = 1,
    Tritan = 2,
}

const fn ln_const(mut x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    const LN2: f64 = core::f64::consts::LN_2;
    let mut k = 0i32;
    while x < 0.5 {
        x *= 2.0;
        k -= 1;
    }
    while x > 1.5 {
        x *= 0.5;
        k += 1;
    }
    let t = (x - 1.0) / (x + 1.0);
    let t2 = t * t;
    let mut term = t;
    let mut sum = 0.0;
    let mut i = 0usize;
    while i < 28 {
        sum += term / ((2 * i + 1) as f64);
        term *= t2;
        i += 1;
    }
    2.0 * sum + (k as f64) * LN2
}

const fn exp_const(y: f64) -> f64 {
    let neg = y < 0.0;
    let ay = if neg { -y } else { y };
    let scaled = ay / 16.0;
    let mut sum = 1.0;
    let mut p = 1.0;
    let mut n = 1usize;
    while n < 28 {
        p *= scaled / (n as f64);
        sum += p;
        n += 1;
    }
    // Raise sum to the 16th power via 4 squarings.
    let s2 = sum * sum;
    let s4 = s2 * s2;
    let s8 = s4 * s4;
    let s16 = s8 * s8;
    if neg { 1.0 / s16 } else { s16 }
}

const fn pow_const(x: f64, e: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    exp_const(e * ln_const(x))
}

const fn round_to_u32(v: f64) -> u32 {
    if v <= 0.0 { 0 } else { (v + 0.5) as u32 }
}

const fn round_to_u16(v: f64) -> u16 {
    let r = round_to_u32(v);
    if r > 65_535 { 65_535 } else { r as u16 }
}

const fn build_srgb_to_lin_q24() -> [u32; 256] {
    let mut lut = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let s = (i as f64) / 255.0;
        let lin = if s <= 0.04045 {
            s / 12.92
        } else {
            pow_const((s + 0.055) / 1.055, 2.4)
        };
        lut[i] = round_to_u32(lin * (Q24 as f64));
        i += 1;
    }
    lut
}

const fn build_apca_trc_q24() -> [u32; 256] {
    let mut lut = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let s = (i as f64) / 255.0;
        lut[i] = round_to_u32(pow_const(s, 2.4) * (Q24 as f64));
        i += 1;
    }
    lut
}

const fn build_apca_pow_q16() -> [[u16; 129]; 4] {
    let exps = [1.12, 1.14, 1.30, 1.24];
    let mut out = [[0u16; 129]; 4];
    let mut ei = 0usize;
    while ei < 4 {
        let e = exps[ei];
        let mut i = 0usize;
        while i < 129 {
            let u = (i as f64) / 128.0;
            out[ei][i] = round_to_u16(pow_const(u, e) * 65_535.0);
            i += 1;
        }
        ei += 1;
    }
    out
}

const fn build_apca_blk_clamp_q22() -> [u16; 33] {
    let mut out = [0u16; 33];
    let mut i = 0usize;
    while i < 33 {
        let y = 0.022 * ((i as f64) / 32.0);
        let diff = 0.022 - y;
        out[i] = round_to_u16(pow_const(diff, 1.414) * 4_194_304.0);
        i += 1;
    }
    out
}

const fn build_cbrt_seed_q16() -> [u16; 257] {
    let mut out = [0u16; 257];
    let mut i = 0usize;
    while i < 257 {
        let x = (i as f64) / 256.0;
        out[i] = round_to_u16(pow_const(x, 1.0 / 3.0) * 65_535.0);
        i += 1;
    }
    out
}

/// IEC 61966-2-1 sRGB-to-linear LUT in `Q8.24` (`1_024 B`).
pub const SRGB_TO_LIN_Q24: [u32; 256] = build_srgb_to_lin_q24();
/// APCA-W3 `s^2.4` TRC LUT in `Q8.24` (`1_024 B`).
pub const APCA_TRC_Q24: [u32; 256] = build_apca_trc_q24();
/// APCA-W3 `u^(2p)` LUTs (`p in [0.56, 0.57, 0.65, 0.62]`) on `u = sqrt(y)` (`1_032 B`).
pub const APCA_POW_Q16: [[u16; 129]; 4] = build_apca_pow_q16();
/// APCA-W3 `(0.022 - y)^1.414` black clamp LUT in `Q22` (`66 B`).
pub const APCA_BLK_CLAMP_Q22: [u16; 33] = build_apca_blk_clamp_q22();
/// Cube-root seed table for `x in [0, 1]` in `Q0.16` (`514 B`).
pub const CBRT_SEED_Q16: [u16; 257] = build_cbrt_seed_q16();

/// Total static ROM size of all fixed-point LUTs (`3_660 B <= 4_096 B`, `Target`).
pub const THEME_LUT_ROM_BYTES: usize = core::mem::size_of_val(&SRGB_TO_LIN_Q24)
    + core::mem::size_of_val(&APCA_TRC_Q24)
    + core::mem::size_of_val(&APCA_POW_Q16)
    + core::mem::size_of_val(&APCA_BLK_CLAMP_Q22)
    + core::mem::size_of_val(&CBRT_SEED_Q16);

const _: () = assert!(THEME_LUT_ROM_BYTES <= 4_096);

const APCA_S_RCO_Q24: u64 = 3_568_060; // 0.2126729 * 2^24
const APCA_S_GCO_Q24: u64 = 11_998_263; // 0.7151522 * 2^24
const APCA_S_BCO_Q24: u64 = 1_210_896; // 0.0721750 * 2^24
const APCA_BLK_THRS_Q24: u64 = 369_099; // 0.022 * 2^24
const APCA_DELTA_Y_MIN_Q24: u64 = 8_389; // 0.0005 * 2^24
const APCA_SCALE_Q16: u64 = 74_711; // 1.14 * 2^16
const APCA_LO_CLIP_Q16: i64 = 6_554; // 0.1 * 2^16
const APCA_LO_OFFSET_Q16: i64 = 1_769; // 0.027 * 2^16

// Machado (2009) s = 1.0 linear-RGB simulation matrices in Q24.
const MACHADO_PROTAN_Q24: [[i64; 3]; 3] = [
    [2_554_935, 17_659_416, -3_437_115],
    [1_921_042, 13_191_604, 1_664_568],
    [-65_129, -807_253, 17_649_600],
];
const MACHADO_DEUTAN_Q24: [[i64; 3]; 3] = [
    [6_162_641, 14_439_247, -3_824_668],
    [4_699_046, 11_282_693, 795_458],
    [-198_307, 720_414, 16_255_128],
];
const MACHADO_TRITAN_Q24: [[i64; 3]; 3] = [
    [21_064_265, -1_287_633, -2_999_416],
    [-1_315_519, 15_616_384, 2_476_350],
    [79_407, 11_599_213, 5_098_604],
];

// OKLab matrices in Q24.
const RGB_TO_LMS_Q24: [[i64; 3]; 3] = [
    [6_915_929, 8_998_175, 863_120],
    [3_555_152, 11_420_244, 1_801_822],
    [1_481_470, 4_726_459, 10_569_289],
];
const LMS_TO_OKLAB_Q24: [[i64; 3]; 3] = [
    [3_530_837, 13_314_697, -68_318],
    [33_185_310, -40_745_021, 7_559_710],
    [434_598, 13_132_732, -13_567_329],
];

const fn isqrt_u128(n: u128) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut x = 1u128 << ((128 - n.leading_zeros()).div_ceil(2));
    loop {
        let next = (x + n / x) >> 1;
        if next >= x {
            return x as u64;
        }
        x = next;
    }
}

const fn icbrt_q24(x_q24: u64) -> u64 {
    if x_q24 == 0 {
        return 0;
    }
    let clamped = if x_q24 > Q24 { Q24 } else { x_q24 };
    // Map [0, Q24] to 256 intervals in CBRT_SEED_Q16.
    let idx = (clamped >> 16) as usize;
    let lo = CBRT_SEED_Q16[idx] as u64;
    let hi = if idx < 256 {
        CBRT_SEED_Q16[idx + 1] as u64
    } else {
        65_535
    };
    let frac = clamped & 0xFFFF;
    let seed_q16 = lo + (((hi - lo) * frac) >> 16);
    let s = seed_q16 << 8;
    let mut r = (if s == 0 { 1 } else { s }) as u128;
    // Target r^3 == clamped * Q24^2.
    let target = (clamped as u128) << 48;
    let mut iter = 0;
    while iter < 3 {
        let r2 = r * r;
        if r2 == 0 {
            break;
        }
        let q = target / r2;
        r = (2 * r + q) / 3;
        if r == 0 {
            r = 1;
        }
        iter += 1;
    }
    r as u64
}

const fn apca_blk_clamp_q24(y_q24: u64) -> u64 {
    if y_q24 >= APCA_BLK_THRS_Q24 {
        return y_q24;
    }
    // Scale y into [0, 32 << 16].
    let scaled = (y_q24 * (32 * Q16)) / APCA_BLK_THRS_Q24;
    let idx = (scaled >> 16) as usize;
    let idx_c = if idx >= 32 { 32 } else { idx };
    let lo = APCA_BLK_CLAMP_Q22[idx_c] as u64;
    let hi = if idx_c < 32 {
        APCA_BLK_CLAMP_Q22[idx_c + 1] as u64
    } else {
        0
    };
    let frac = scaled & 0xFFFF;
    let interp_q22 = lo - (((lo - hi) * frac) >> 16);
    y_q24 + (interp_q22 << 2)
}

const fn apca_pow_lookup_q16(y_q24: u64, table_idx: usize) -> u64 {
    if y_q24 == 0 {
        return 0;
    }
    let clamped = if y_q24 > Q24 { Q24 } else { y_q24 };
    // u = sqrt(y) in Q16.
    let u_q16 = isqrt_u128((clamped as u128) << 8);
    let idx = (u_q16 >> 9) as usize; // 0..=128
    let idx_c = if idx >= 128 { 128 } else { idx };
    let frac = u_q16 & 0x1FF;
    let lo = APCA_POW_Q16[table_idx][idx_c] as u64;
    let hi = if idx_c < 128 {
        APCA_POW_Q16[table_idx][idx_c + 1] as u64
    } else {
        65_535
    };
    lo + (((hi - lo) * frac) >> 9)
}

const fn apca_luminance_q24(argb: u32) -> u64 {
    let r = ((argb >> 16) & 0xFF) as usize;
    let g = ((argb >> 8) & 0xFF) as usize;
    let b = (argb & 0xFF) as usize;
    let y = (APCA_S_RCO_Q24 * (APCA_TRC_Q24[r] as u64)
        + APCA_S_GCO_Q24 * (APCA_TRC_Q24[g] as u64)
        + APCA_S_BCO_Q24 * (APCA_TRC_Q24[b] as u64))
        >> 24;
    apca_blk_clamp_q24(y)
}

/// Computes APCA-W3 `|Lc|` in `Q16.16` (`1.0 Lc == 65_536`) using zero floating-point ops.
#[must_use]
pub const fn apca_lc_abs_q16(text_argb: u32, bg_argb: u32) -> u32 {
    let y_txt = apca_luminance_q24(text_argb);
    let y_bg = apca_luminance_q24(bg_argb);
    let dy = y_bg.abs_diff(y_txt);
    if dy < APCA_DELTA_Y_MIN_Q24 {
        return 0;
    }
    let lc_q16 = if y_bg > y_txt {
        let bg_p = apca_pow_lookup_q16(y_bg, 0) as i64;
        let txt_p = apca_pow_lookup_q16(y_txt, 1) as i64;
        let sapc = ((bg_p - txt_p) * (APCA_SCALE_Q16 as i64)) >> 16;
        if sapc < APCA_LO_CLIP_Q16 {
            0
        } else {
            (sapc - APCA_LO_OFFSET_Q16) * 100
        }
    } else {
        let bg_p = apca_pow_lookup_q16(y_bg, 2) as i64;
        let txt_p = apca_pow_lookup_q16(y_txt, 3) as i64;
        let sapc = ((bg_p - txt_p) * (APCA_SCALE_Q16 as i64)) >> 16;
        if sapc > -APCA_LO_CLIP_Q16 {
            0
        } else {
            (sapc + APCA_LO_OFFSET_Q16) * 100
        }
    };
    lc_q16.unsigned_abs() as u32
}

const fn mat3_mul_q24(mat: &[[i64; 3]; 3], v: [i64; 3]) -> [i64; 3] {
    [
        ((mat[0][0] as i128 * v[0] as i128
            + mat[0][1] as i128 * v[1] as i128
            + mat[0][2] as i128 * v[2] as i128)
            / Q24_I128) as i64,
        ((mat[1][0] as i128 * v[0] as i128
            + mat[1][1] as i128 * v[1] as i128
            + mat[1][2] as i128 * v[2] as i128)
            / Q24_I128) as i64,
        ((mat[2][0] as i128 * v[0] as i128
            + mat[2][1] as i128 * v[1] as i128
            + mat[2][2] as i128 * v[2] as i128)
            / Q24_I128) as i64,
    ]
}

const fn clamp_unit_q24(v: i64) -> i64 {
    if v < 0 {
        0
    } else if v > Q24 as i64 {
        Q24 as i64
    } else {
        v
    }
}

/// Simulates Machado (2009) `s = 1.0` CVD and converts to OKLab `[L, a, b]` in `Q16.16`.
#[must_use]
pub const fn simulate_machado_oklab_q16(argb: u32, kind: CvdKind) -> [i32; 3] {
    let r = SRGB_TO_LIN_Q24[((argb >> 16) & 0xFF) as usize] as i64;
    let g = SRGB_TO_LIN_Q24[((argb >> 8) & 0xFF) as usize] as i64;
    let b = SRGB_TO_LIN_Q24[(argb & 0xFF) as usize] as i64;
    let mat = match kind {
        CvdKind::Protan => &MACHADO_PROTAN_Q24,
        CvdKind::Deutan => &MACHADO_DEUTAN_Q24,
        CvdKind::Tritan => &MACHADO_TRITAN_Q24,
    };
    let sim = mat3_mul_q24(mat, [r, g, b]);
    let srgb_lin = [
        clamp_unit_q24(sim[0]),
        clamp_unit_q24(sim[1]),
        clamp_unit_q24(sim[2]),
    ];
    let lms = mat3_mul_q24(&RGB_TO_LMS_Q24, srgb_lin);
    let lms_cbrt = [
        icbrt_q24(clamp_unit_q24(lms[0]) as u64) as i64,
        icbrt_q24(clamp_unit_q24(lms[1]) as u64) as i64,
        icbrt_q24(clamp_unit_q24(lms[2]) as u64) as i64,
    ];
    let lab_q24 = mat3_mul_q24(&LMS_TO_OKLAB_Q24, lms_cbrt);
    [
        (lab_q24[0] >> 8) as i32,
        (lab_q24[1] >> 8) as i32,
        (lab_q24[2] >> 8) as i32,
    ]
}

/// Computes Euclidean OKLab separation `ΔE_OK` in `Q16.16` using integer `isqrt`.
#[must_use]
pub const fn oklab_delta_e_q16(a: [i32; 3], b: [i32; 3]) -> u32 {
    let dl = a[0] as i128 - b[0] as i128;
    let da = a[1] as i128 - b[1] as i128;
    let db = a[2] as i128 - b[2] as i128;
    let sq = (dl * dl + da * da + db * db) as u128;
    isqrt_u128(sq) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{
        MACHADO_DEUTAN, MACHADO_PROTAN, MACHADO_TRITAN, PRANGRI_DARK, PRANGRI_LIGHT, apca_lc_abs,
        oklab_delta_e, simulate_machado_oklab,
    };

    #[test]
    fn lut_apca_within_0_05_lc_of_oracle() {
        let mut max_err = 0.0_f64;
        for tokens in [&PRANGRI_DARK, &PRANGRI_LIGHT] {
            let fgs = [
                tokens.fg_primary,
                tokens.fg_secondary,
                tokens.fg_muted,
                tokens.fg_disabled,
                tokens.accent_on_primary,
            ];
            let bgs = [
                tokens.bg_canvas,
                tokens.bg_recessed,
                tokens.bg_elevated,
                tokens.bg_overlay,
                tokens.accent_primary,
                tokens.accent_hover,
                tokens.accent_active,
            ];
            for fg in fgs {
                for bg in bgs {
                    let oracle = apca_lc_abs(fg, bg);
                    let got = f64::from(apca_lc_abs_q16(fg, bg)) / 65_536.0;
                    let err = (oracle - got).abs();
                    if err > max_err {
                        max_err = err;
                    }
                    assert!(
                        err <= 0.05,
                        "APCA LUT err {err:.4} > 0.05 for fg=0x{fg:08X} bg=0x{bg:08X} (oracle={oracle:.3} got={got:.3})"
                    );
                }
            }
        }
        assert!(max_err <= 0.05);
    }

    #[test]
    fn lut_machado_oklab_within_0_0005_of_oracle() {
        let kinds = [
            (CvdKind::Protan, &MACHADO_PROTAN),
            (CvdKind::Deutan, &MACHADO_DEUTAN),
            (CvdKind::Tritan, &MACHADO_TRITAN),
        ];
        for tokens in [&PRANGRI_DARK, &PRANGRI_LIGHT] {
            let colors = [
                tokens.cvd_status_pass,
                tokens.cvd_status_warn,
                tokens.cvd_status_fail,
                tokens.cvd_status_info,
            ];
            for (kind, mat) in kinds {
                for i in 0..colors.len() {
                    for j in (i + 1)..colors.len() {
                        let o_a = simulate_machado_oklab(colors[i], mat);
                        let o_b = simulate_machado_oklab(colors[j], mat);
                        let oracle = oklab_delta_e(o_a, o_b);

                        let q_a = simulate_machado_oklab_q16(colors[i], kind);
                        let q_b = simulate_machado_oklab_q16(colors[j], kind);
                        let got = f64::from(oklab_delta_e_q16(q_a, q_b)) / 65_536.0;
                        let err = (oracle - got).abs();
                        assert!(
                            err <= 0.0005,
                            "OKLab LUT err {err:.6} > 0.0005 for {kind:?} pair ({i},{j}) (oracle={oracle:.6} got={got:.6})"
                        );
                    }
                }
            }
        }
    }
}
