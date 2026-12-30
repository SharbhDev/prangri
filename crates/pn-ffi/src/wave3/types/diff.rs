use super::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPixelDiffAcc {
    pub diff_pixels: u64,
    pub sum_delta: u64,
    pub left_fnv1a64: u64,
    pub right_fnv1a64: u64,
    pub width: u32,
    pub height: u32,
    pub max_diff_ratio_ppm: u32,
    pub idx: u32,
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
    pub max_channel_delta: u8,
    pub max_delta_obs: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFgIouAcc {
    pub fg_left_pixels: u64,
    pub fg_right_pixels: u64,
    pub fg_intersection: u64,
    pub fg_union: u64,
    pub bg_r: u8,
    pub bg_g: u8,
    pub bg_b: u8,
    pub bg_a: u8,
    pub max_channel_delta: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFgIouReportPod {
    pub fg_left_pixels: u64,
    pub fg_right_pixels: u64,
    pub fg_intersection: u64,
    pub fg_union: u64,
    pub fg_iou_ppm: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPixelDiffReportPod {
    pub total_pixels: u64,
    pub diff_pixels: u64,
    pub left_fnv1a64: u64,
    pub right_fnv1a64: u64,
    pub width: u32,
    pub height: u32,
    pub diff_ratio_ppm: u32,
    pub mean_abs_delta_x100: u32,
    pub bbox_x: i32,
    pub bbox_y: i32,
    pub bbox_w: u32,
    pub bbox_h: u32,
    pub max_channel_delta_observed: u8,
    pub has_bbox: u8,
    pub passed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPpmBuf256 {
    pub len: u32,
    pub bytes: SrxArrU8_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPpmHeaderOut {
    pub fnv1a64: u64,
    pub width: u32,
    pub height: u32,
    pub maxval: u32,
    pub data_offset: u32,
    pub expected_payload: u32,
    pub actual_payload: u32,
    pub status: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTokenParseOut {
    pub next_pos: u32,
    pub value: u32,
    pub ok: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSwatchColorsPod {
    pub bg_canvas: u32,
    pub bg_recessed: u32,
    pub fg_primary: u32,
    pub fg_muted: u32,
    pub border: u32,
    pub accent: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSafetyCardColorsPod {
    pub bg: u32,
    pub fg: u32,
    pub border: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSwatchRectOp {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub color_argb: u32,
    pub radius_px: u16,
    pub band: u8,
    pub valid: u8,
}
