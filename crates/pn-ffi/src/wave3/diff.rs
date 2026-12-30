use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_diff
    fn sn_pixeldiff__pixeldiff_check_dims(lw: u32, lh: u32, rw: u32, rh: u32) -> u8;
    fn sn_pixeldiff__pixeldiff_ppm_header_fnv1a64(width: u32, height: u32) -> u64;
    #[allow(clippy::too_many_arguments)]
    fn sn_pixeldiff__pixeldiff_max_delta(
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) -> u8;
    fn sn_pixeldiff__pixeldiff_init(
        width: u32,
        height: u32,
        max_channel_delta: u8,
        max_diff_ratio_ppm: u32,
    ) -> SrxPixelDiffAcc;
    #[allow(clippy::too_many_arguments)]
    fn sn_pixeldiff__pixeldiff_step(
        acc: *mut SrxPixelDiffAcc,
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) -> u8;
    fn sn_pixeldiff__pixeldiff_finish(acc: *const SrxPixelDiffAcc) -> SrxPixelDiffReportPod;
    #[allow(clippy::too_many_arguments)]
    fn sn_pixeldiff__pixeldiff_heatmap_argb(
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
        max_channel_delta: u8,
    ) -> u32;

    fn sn_ppm__ppm_buf_new() -> SrxPpmBuf256;
    fn sn_ppm__ppm_buf_push(b: *mut SrxPpmBuf256, byte: u8) -> u8;
    fn sn_ppm__ppm_parse_header_and_hash(
        buf: *const SrxPpmBuf256,
        total_bytes: u32,
    ) -> SrxPpmHeaderOut;
    fn sn_ppm__ppm_pixel_argb(
        buf: *const SrxPpmBuf256,
        data_offset: u32,
        width: u32,
        x: u32,
        y: u32,
    ) -> u32;

    fn sn_swatch__swatch_sheet_op(
        index: u32,
        colors: SrxSwatchColorsPod,
        low: SrxSafetyCardColorsPod,
        med: SrxSafetyCardColorsPod,
        high: SrxSafetyCardColorsPod,
        blocked: SrxSafetyCardColorsPod,
    ) -> SrxSwatchRectOp;

    fn sn_diff_pixeldiff_verify() -> u32;
    fn sn_diff_ppm_verify() -> u32;
    fn sn_diff_swatch_verify() -> u32;
    fn sn_diff_fg_iou_verify() -> u32;
    fn sn_fg_iou__fg_iou_init(bg_argb: u32, max_channel_delta: u8) -> SrxFgIouAcc;
    #[allow(clippy::too_many_arguments)]
    fn sn_fg_iou__fg_iou_step(
        acc: *mut SrxFgIouAcc,
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    );
    fn sn_fg_iou__fg_iou_finish(acc: *const SrxFgIouAcc) -> SrxFgIouReportPod;
    fn sn_fg_iou__fg_iou_passed(report: *const SrxFgIouReportPod, min_fg_iou_ppm: u32) -> u8;
}

pub fn pixeldiff_check_dims(lw: u32, lh: u32, rw: u32, rh: u32) -> u8 {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_check_dims(lw, lh, rw, rh)
    }
}

pub fn pixeldiff_ppm_header_fnv1a64(width: u32, height: u32) -> u64 {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_ppm_header_fnv1a64(width, height)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pixeldiff_max_delta(lr: u8, lg: u8, lb: u8, la: u8, rr: u8, rg: u8, rb: u8, ra: u8) -> u8 {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_max_delta(lr, lg, lb, la, rr, rg, rb, ra)
    }
}

pub fn pixeldiff_init(
    width: u32,
    height: u32,
    max_channel_delta: u8,
    max_diff_ratio_ppm: u32,
) -> SrxPixelDiffAcc {
    // SAFETY: Pure value constructor matching `pn_diff.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_init(width, height, max_channel_delta, max_diff_ratio_ppm)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pixeldiff_step(
    acc: &mut SrxPixelDiffAcc,
    lr: u8,
    lg: u8,
    lb: u8,
    la: u8,
    rr: u8,
    rg: u8,
    rb: u8,
    ra: u8,
) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_step(acc, lr, lg, lb, la, rr, rg, rb, ra)
    }
}

pub fn pixeldiff_finish(acc: &SrxPixelDiffAcc) -> SrxPixelDiffReportPod {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_finish(acc)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn pixeldiff_heatmap_argb(
    lr: u8,
    lg: u8,
    lb: u8,
    la: u8,
    rr: u8,
    rg: u8,
    rb: u8,
    ra: u8,
    max_channel_delta: u8,
) -> u32 {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_pixeldiff__pixeldiff_heatmap_argb(lr, lg, lb, la, rr, rg, rb, ra, max_channel_delta)
    }
}

pub fn ppm_buf_new() -> SrxPpmBuf256 {
    // SAFETY: Pure value constructor matching `pn_diff.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_ppm__ppm_buf_new()
    }
}

pub fn ppm_buf_push(b: &mut SrxPpmBuf256, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_ppm__ppm_buf_push(b, byte) != 0
    }
}

pub fn ppm_parse_header_and_hash(buf: &SrxPpmBuf256, total_bytes: u32) -> SrxPpmHeaderOut {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_ppm__ppm_parse_header_and_hash(buf, total_bytes)
    }
}

pub fn ppm_pixel_argb(buf: &SrxPpmBuf256, data_offset: u32, width: u32, x: u32, y: u32) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_ppm__ppm_pixel_argb(buf, data_offset, width, x, y)
    }
}

pub fn swatch_sheet_op(
    index: u32,
    colors: SrxSwatchColorsPod,
    low: SrxSafetyCardColorsPod,
    med: SrxSafetyCardColorsPod,
    high: SrxSafetyCardColorsPod,
    blocked: SrxSafetyCardColorsPod,
) -> SrxSwatchRectOp {
    // SAFETY: Pure value function matching `pn_diff.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_swatch__swatch_sheet_op(index, colors, low, med, high, blocked)
    }
}

pub fn pixeldiff_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff_pixeldiff_verify()
    }
}

pub fn fg_iou_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff_fg_iou_verify()
    }
}

pub fn fg_iou_init(bg_argb: u32, max_channel_delta: u8) -> SrxFgIouAcc {
    // SAFETY: Pure scalar constructor matching `pn_diff.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_fg_iou__fg_iou_init(bg_argb, max_channel_delta)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fg_iou_step(
    acc: &mut SrxFgIouAcc,
    lr: u8,
    lg: u8,
    lb: u8,
    la: u8,
    rr: u8,
    rg: u8,
    rb: u8,
    ra: u8,
) {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_fg_iou__fg_iou_step(acc, lr, lg, lb, la, rr, rg, rb, ra);
    }
}

pub fn fg_iou_finish(acc: &SrxFgIouAcc) -> SrxFgIouReportPod {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_fg_iou__fg_iou_finish(acc)
    }
}

pub fn fg_iou_passed(report: &SrxFgIouReportPod, min_fg_iou_ppm: u32) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_fg_iou__fg_iou_passed(report, min_fg_iou_ppm) != 0
    }
}

pub fn ppm_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff_ppm_verify()
    }
}

pub fn swatch_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff_swatch_verify()
    }
}
