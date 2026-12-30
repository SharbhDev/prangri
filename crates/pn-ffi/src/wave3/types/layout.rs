use super::*;

// ---------------------------------------------------------------------------
// wave3/pn_layout
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSplitRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSplitOut8 {
    pub count: u32,
    pub x: SrxArrI32_8,
    pub y: SrxArrI32_8,
    pub width: SrxArrU32_8,
    pub height: SrxArrU32_8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxHeightIndex128 {
    pub line_count: u32,
    pub prefix: SrxArrU32_129,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxHeightOffset {
    pub found: u8,
    pub offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLineAtYResult {
    pub found: u8,
    pub line_idx: u32,
    pub offset_in_line: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLineRange {
    pub start: u32,
    pub end: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxUtf8Line256 {
    pub bytes: SrxArrU8_256,
    pub len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxUtf8Step {
    pub codepoint: u32,
    pub byte_len: u32,
    pub valid: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOffsetResult {
    pub found: u8,
    pub offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWrapSpans32 {
    pub count: u32,
    pub starts: SrxArrU32_32,
    pub ends: SrxArrU32_32,
}
