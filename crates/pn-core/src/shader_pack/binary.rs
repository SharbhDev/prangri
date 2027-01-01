//! Pure-data `SRXSPK01` binary shader pack structural parser (`ADR-0018`, `PN-F-041`).
//!
//! Cryptographic digest verification (`pack_blake3`, `payload_blake3`, Ed25519 signatures)
//! stays at the host or leaf crate seam. This module performs zero I/O, zero unsafe code,
//! and zero crypto.

use std::collections::BTreeSet;

use crate::sanitize::is_unsafe_ui_char;

use super::{
    MAX_BUILTIN_TEXTURE_SAMPLES, MAX_LAYER0_TEXTURE_SAMPLES, MAX_LOCAL_BYTES, MAX_LOOP_TRIP,
    MAX_PAYLOAD_BYTES, MAX_SOURCE_BYTES, MAX_UNIFORM_BYTES, MAX_WEIGHTED_IR_OPS, ShaderCostReceipt,
    ShaderPackError, ShaderPackManifestView, ShaderProfileTier, ShaderTargetKind,
};

/// Eight-byte magic header for the `SRXSPK01` binary shader pack container.
pub const SRXSPK01_MAGIC: &[u8; 8] = b"SRXSPK01";

/// Supported `SRXSPK01` binary schema version.
pub const SRXSPK01_SCHEMA_VER: u16 = 1;

/// Maximum accepted `SRXSPK01` binary pack size in bytes (`320 KiB`).
pub const MAX_SRXSPK01_PACK_BYTES: usize = 320 * 1024;

/// Maximum UTF-8 byte length for `compiler_ver`.
pub const MAX_COMPILER_VER_BYTES: usize = 64;

/// Maximum reflected uniform entries per shader pack.
pub const MAX_UNIFORMS: usize = 64;

/// Maximum UTF-8 byte length for a uniform field name or type label.
pub const MAX_UNIFORM_STR_BYTES: usize = 64;

/// Maximum UTF-8 byte length for a target shader-model label.
pub const MAX_TARGET_MODEL_BYTES: usize = 32;

/// Canonical backend target order stored in every `SRXSPK01` pack.
pub const CANONICAL_SHADER_TARGETS: [ShaderTargetKind; 4] = [
    ShaderTargetKind::Wgsl,
    ShaderTargetKind::Msl,
    ShaderTargetKind::HlslSm5,
    ShaderTargetKind::Spirv,
];

const DIGEST_LEN: usize = 32;
const HEADER_LEN: usize = 8 + 2 + 1 + 1;
const MIN_PACK_BYTES: usize = HEADER_LEN + DIGEST_LEN;
const SPIRV_MAGIC_LE: [u8; 4] = [0x03, 0x02, 0x23, 0x07];
const MIN_SPIRV_BYTES: usize = 20;

/// Reflected uniform buffer field entry inside an `SRXSPK01` binary pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderPackUniform {
    /// Field identifier (unique within the pack).
    pub name: String,
    /// Shader type label (for example `vec4<f32>`).
    pub ty: String,
    /// Byte offset inside the uniform buffer (`< cost_receipt.uniform_bytes`).
    pub offset_bytes: u32,
}

/// Extracted single-target payload slice from an `SRXSPK01` binary pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderPackTargetSlice {
    /// Backend shader target.
    pub target: ShaderTargetKind,
    /// Canonical shader-model label (for example `wgsl-1.0`).
    pub target_model: String,
    /// Embedded raw BLAKE3 digest (verified by the host/leaf crate seam).
    pub payload_blake3: [u8; DIGEST_LEN],
    /// Raw backend payload bytes.
    pub payload: Vec<u8>,
}

/// Structurally parsed `SRXSPK01` multi-target shader pack (`Gfx-M2`).
///
/// Security scope: structure, UTF-8 cleanliness, canonical ordering, and static cost caps only.
/// The host or leaf crate must verify `pack_blake3`, `payload_blake3`, and origin signatures
/// before GPU submission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SrxShaderPackBinary {
    /// Binary container schema version (always `1`).
    pub schema_ver: u16,
    /// Compiler version string embedded at build time.
    pub compiler_ver: String,
    /// Verified profile tier.
    pub profile_tier: ShaderProfileTier,
    /// Always `true`; fast-math relaxations are forbidden.
    pub no_fast_math: bool,
    /// Embedded raw BLAKE3 digest of the shader source.
    pub source_blake3: [u8; DIGEST_LEN],
    /// Static cost metrics extracted from the binary header.
    pub cost_receipt: ShaderCostReceipt,
    /// Reflected uniform fields.
    pub uniforms: Vec<ShaderPackUniform>,
    /// Backend target payloads in canonical order `[Wgsl, Msl, HlslSm5, Spirv]`.
    pub targets: [ShaderPackTargetSlice; 4],
    /// Embedded raw BLAKE3 trailer digest over all bytes before the final `32` bytes.
    pub pack_blake3: [u8; DIGEST_LEN],
}

impl SrxShaderPackBinary {
    /// Returns the payload slice for `kind` in O(1) time.
    #[must_use]
    pub const fn target(&self, kind: ShaderTargetKind) -> &ShaderPackTargetSlice {
        let idx = match kind {
            ShaderTargetKind::Wgsl => 0,
            ShaderTargetKind::Msl => 1,
            ShaderTargetKind::HlslSm5 => 2,
            ShaderTargetKind::Spirv => 3,
        };
        &self.targets[idx]
    }

    /// Projects the selected target into a [`ShaderPackManifestView`] compatible with
    /// [`super::validate_shader_pack_manifest`] and workbench installation.
    ///
    /// Security scope: `source_blake3` and `payload_blake3` remain unverified until checked
    /// at the host or leaf crate seam.
    #[must_use]
    pub fn as_manifest_view(&self, kind: ShaderTargetKind) -> ShaderPackManifestView {
        let slice = self.target(kind);
        let mut cost = self.cost_receipt;
        cost.payload_bytes = u32::try_from(slice.payload.len()).unwrap_or(u32::MAX);
        ShaderPackManifestView {
            schema_ver: u32::from(self.schema_ver),
            profile_tier: self.profile_tier,
            target_kind: kind,
            no_fast_math: self.no_fast_math,
            source_blake3: encode_lower_hex_32(&self.source_blake3),
            payload_blake3: encode_lower_hex_32(&slice.payload_blake3),
            cost,
        }
    }
}

/// Returns the canonical shader-model label expected in `SRXSPK01` packs for `kind`.
#[must_use]
pub const fn canonical_target_model(kind: ShaderTargetKind) -> &'static str {
    match kind {
        ShaderTargetKind::Wgsl => "wgsl-1.0",
        ShaderTargetKind::Msl => "msl-2.1",
        ShaderTargetKind::HlslSm5 => "hlsl-5.0",
        ShaderTargetKind::Spirv => "spv-1.3",
    }
}

fn is_unsafe_metadata_char(c: char) -> bool {
    is_unsafe_ui_char(c) || c == '\u{202F}'
}

fn is_unsafe_payload_char(c: char) -> bool {
    if matches!(c, '\n' | '\r' | '\t') {
        return false;
    }
    is_unsafe_ui_char(c) || c == '\u{202F}'
}

fn encode_lower_hex_32(bytes: &[u8; DIGEST_LEN]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(DIGEST_LEN * 2);
    for &b in bytes {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 0x0F)]));
    }
    out
}

fn decode_profile_tier(raw: u8) -> Result<ShaderProfileTier, ShaderPackError> {
    match raw {
        0 => Ok(ShaderProfileTier::Layer0BgV1),
        1 => Ok(ShaderProfileTier::BuiltinPostFxV1),
        _ => Err(ShaderPackError::InvalidProfileTier),
    }
}

fn decode_target_kind(raw: u8) -> Result<ShaderTargetKind, ShaderPackError> {
    match raw {
        0 => Ok(ShaderTargetKind::Wgsl),
        1 => Ok(ShaderTargetKind::Msl),
        2 => Ok(ShaderTargetKind::HlslSm5),
        3 => Ok(ShaderTargetKind::Spirv),
        _ => Err(ShaderPackError::InvalidTargetKind),
    }
}

fn is_text_target(kind: ShaderTargetKind) -> bool {
    !matches!(kind, ShaderTargetKind::Spirv)
}

struct Cursor<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    const fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    const fn is_empty(&self) -> bool {
        self.offset >= self.data.len()
    }

    fn read_slice(&mut self, len: usize, msg: &'static str) -> Result<&'a [u8], ShaderPackError> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or(ShaderPackError::InvalidPackBinary(msg))?;
        let slice = self
            .data
            .get(self.offset..end)
            .ok_or(ShaderPackError::InvalidPackBinary(msg))?;
        self.offset = end;
        Ok(slice)
    }

    fn read_array<const N: usize>(
        &mut self,
        msg: &'static str,
    ) -> Result<[u8; N], ShaderPackError> {
        let slice = self.read_slice(N, msg)?;
        slice
            .try_into()
            .map_err(|_| ShaderPackError::InvalidPackBinary(msg))
    }

    fn read_u8(&mut self, msg: &'static str) -> Result<u8, ShaderPackError> {
        Ok(self.read_array::<1>(msg)?[0])
    }

    fn read_u16_le(&mut self, msg: &'static str) -> Result<u16, ShaderPackError> {
        Ok(u16::from_le_bytes(self.read_array::<2>(msg)?))
    }

    fn read_u32_le(&mut self, msg: &'static str) -> Result<u32, ShaderPackError> {
        Ok(u32::from_le_bytes(self.read_array::<4>(msg)?))
    }

    fn read_clean_string(
        &mut self,
        max_len: usize,
        len_msg: &'static str,
        trunc_msg: &'static str,
        utf8_msg: &'static str,
    ) -> Result<String, ShaderPackError> {
        let len = usize::from(self.read_u16_le(trunc_msg)?);
        if len == 0 {
            return Err(ShaderPackError::InvalidPackBinary(
                "metadata string must not be empty",
            ));
        }
        if len > max_len {
            return Err(ShaderPackError::InvalidPackBinary(len_msg));
        }
        let raw = self.read_slice(len, trunc_msg)?;
        let text =
            core::str::from_utf8(raw).map_err(|_| ShaderPackError::InvalidPackBinary(utf8_msg))?;
        if text.chars().any(is_unsafe_metadata_char) {
            return Err(ShaderPackError::UnsafeUnicode);
        }
        Ok(text.to_owned())
    }
}

fn read_and_validate_cost(
    cursor: &mut Cursor<'_>,
    profile: ShaderProfileTier,
) -> Result<ShaderCostReceipt, ShaderPackError> {
    let source_bytes = cursor.read_u32_le("truncated cost_receipt.source_bytes")?;
    let weighted_ir_ops = cursor.read_u32_le("truncated cost_receipt.weighted_ir_ops")?;
    let texture_samples = u32::from(cursor.read_u8("truncated cost_receipt.texture_samples")?);
    let uniform_bytes = cursor.read_u32_le("truncated cost_receipt.uniform_bytes")?;
    let local_bytes = cursor.read_u32_le("truncated cost_receipt.local_bytes")?;
    let max_loop_trip = u32::from(cursor.read_u8("truncated cost_receipt.max_loop_trip")?);

    if source_bytes > MAX_SOURCE_BYTES {
        return Err(ShaderPackError::SourceBytesExceeded {
            found: source_bytes,
            max: MAX_SOURCE_BYTES,
        });
    }
    if weighted_ir_ops > MAX_WEIGHTED_IR_OPS {
        return Err(ShaderPackError::WeightedIrOpsExceeded {
            found: weighted_ir_ops,
            max: MAX_WEIGHTED_IR_OPS,
        });
    }
    let max_samples = match profile {
        ShaderProfileTier::Layer0BgV1 => MAX_LAYER0_TEXTURE_SAMPLES,
        ShaderProfileTier::BuiltinPostFxV1 => MAX_BUILTIN_TEXTURE_SAMPLES,
    };
    if texture_samples > max_samples {
        return Err(ShaderPackError::TextureSamplesExceeded {
            tier: profile,
            found: texture_samples,
            max: max_samples,
        });
    }
    if uniform_bytes > MAX_UNIFORM_BYTES {
        return Err(ShaderPackError::UniformBytesExceeded {
            found: uniform_bytes,
            max: MAX_UNIFORM_BYTES,
        });
    }
    if local_bytes > MAX_LOCAL_BYTES {
        return Err(ShaderPackError::LocalBytesExceeded {
            found: local_bytes,
            max: MAX_LOCAL_BYTES,
        });
    }
    if max_loop_trip > MAX_LOOP_TRIP {
        return Err(ShaderPackError::LoopTripExceeded {
            found: max_loop_trip,
            max: MAX_LOOP_TRIP,
        });
    }

    Ok(ShaderCostReceipt {
        source_bytes,
        weighted_ir_ops,
        texture_samples,
        uniform_bytes,
        local_bytes,
        payload_bytes: 0,
        max_loop_trip,
    })
}

fn read_uniforms(
    cursor: &mut Cursor<'_>,
    uniform_bytes: u32,
) -> Result<Vec<ShaderPackUniform>, ShaderPackError> {
    let count = usize::from(cursor.read_u16_le("truncated uniform count")?);
    if count > MAX_UNIFORMS {
        return Err(ShaderPackError::InvalidPackBinary(
            "uniform count exceeds maximum limit",
        ));
    }
    let mut uniforms = Vec::with_capacity(count);
    let mut seen_names: BTreeSet<String> = BTreeSet::new();
    for _ in 0..count {
        let name = cursor.read_clean_string(
            MAX_UNIFORM_STR_BYTES,
            "uniform name exceeds maximum byte limit",
            "truncated uniform name",
            "uniform name is not valid UTF-8",
        )?;
        if !seen_names.insert(name.clone()) {
            return Err(ShaderPackError::InvalidPackBinary(
                "duplicate uniform field name",
            ));
        }
        let ty = cursor.read_clean_string(
            MAX_UNIFORM_STR_BYTES,
            "uniform type exceeds maximum byte limit",
            "truncated uniform type",
            "uniform type is not valid UTF-8",
        )?;
        let offset_bytes = cursor.read_u32_le("truncated uniform offset_bytes")?;
        if uniform_bytes == 0 || offset_bytes >= uniform_bytes {
            return Err(ShaderPackError::InvalidPackBinary(
                "uniform offset_bytes out of bounds",
            ));
        }
        uniforms.push(ShaderPackUniform {
            name,
            ty,
            offset_bytes,
        });
    }
    Ok(uniforms)
}

fn read_targets(cursor: &mut Cursor<'_>) -> Result<[ShaderPackTargetSlice; 4], ShaderPackError> {
    let mut parsed: Vec<ShaderPackTargetSlice> = Vec::with_capacity(CANONICAL_SHADER_TARGETS.len());
    for expected in CANONICAL_SHADER_TARGETS {
        let target_id = cursor.read_u8("truncated target_id")?;
        let target = decode_target_kind(target_id)?;
        if target != expected {
            return Err(ShaderPackError::InvalidPackBinary(
                "target order is not canonical",
            ));
        }
        let target_model = cursor.read_clean_string(
            MAX_TARGET_MODEL_BYTES,
            "target_model exceeds maximum byte limit",
            "truncated target_model",
            "target_model is not valid UTF-8",
        )?;
        if target_model != canonical_target_model(expected) {
            return Err(ShaderPackError::InvalidPackBinary(
                "target_model does not match canonical label",
            ));
        }
        let payload_blake3 = cursor.read_array::<DIGEST_LEN>("truncated payload_blake3")?;
        let payload_len = cursor.read_u32_le("truncated payload_len")?;
        if payload_len == 0 {
            return Err(ShaderPackError::InvalidPackBinary("empty target payload"));
        }
        if payload_len > MAX_PAYLOAD_BYTES {
            return Err(ShaderPackError::PayloadBytesExceeded {
                found: payload_len,
                max: MAX_PAYLOAD_BYTES,
            });
        }
        let payload_len_usize = usize::try_from(payload_len)
            .map_err(|_| ShaderPackError::InvalidPackBinary("payload_len overflows usize"))?;
        let payload = cursor.read_slice(payload_len_usize, "truncated target payload")?;
        if is_text_target(target) {
            let text = core::str::from_utf8(payload).map_err(|_| {
                ShaderPackError::InvalidPackBinary("text payload is not valid UTF-8")
            })?;
            if text.chars().any(is_unsafe_payload_char) {
                return Err(ShaderPackError::UnsafeUnicode);
            }
        } else if payload.len() < MIN_SPIRV_BYTES
            || !payload.len().is_multiple_of(4)
            || !payload.starts_with(&SPIRV_MAGIC_LE)
        {
            return Err(ShaderPackError::InvalidPackBinary(
                "SPIR-V payload has invalid header or alignment",
            ));
        }
        parsed.push(ShaderPackTargetSlice {
            target,
            target_model,
            payload_blake3,
            payload: payload.to_vec(),
        });
    }

    parsed
        .try_into()
        .map_err(|_| ShaderPackError::InvalidPackBinary("expected exactly 4 target slices"))
}

/// Structurally parses an untrusted `SRXSPK01` binary shader pack without cryptographic verification.
///
/// The caller (host or leaf crate) must verify `pack_blake3`, each `payload_blake3`, and any
/// detached Ed25519 signature before submitting payloads to a GPU backend.
pub fn parse_srxspk01_pack(bytes: &[u8]) -> Result<SrxShaderPackBinary, ShaderPackError> {
    if bytes.len() > MAX_SRXSPK01_PACK_BYTES {
        return Err(ShaderPackError::InvalidPackBinary(
            "shader pack exceeds maximum byte limit",
        ));
    }
    if bytes.len() < MIN_PACK_BYTES {
        return Err(ShaderPackError::InvalidPackBinary(
            "shader pack is truncated",
        ));
    }
    let body_len =
        bytes
            .len()
            .checked_sub(DIGEST_LEN)
            .ok_or(ShaderPackError::InvalidPackBinary(
                "shader pack is truncated",
            ))?;
    let body = bytes
        .get(..body_len)
        .ok_or(ShaderPackError::InvalidPackBinary(
            "shader pack body out of bounds",
        ))?;
    let pack_blake3: [u8; DIGEST_LEN] = bytes
        .get(body_len..)
        .and_then(|s| s.try_into().ok())
        .ok_or(ShaderPackError::InvalidPackBinary(
            "invalid pack_blake3 trailer length",
        ))?;

    let mut cursor = Cursor::new(body);
    let magic = cursor.read_array::<8>("truncated header magic")?;
    if &magic != SRXSPK01_MAGIC {
        return Err(ShaderPackError::InvalidPackBinary(
            "invalid SRXSPK01 magic header",
        ));
    }
    let schema_ver = cursor.read_u16_le("truncated schema_ver")?;
    if schema_ver != SRXSPK01_SCHEMA_VER {
        return Err(ShaderPackError::InvalidSchemaVersion {
            found: u32::from(schema_ver),
            expected: u32::from(SRXSPK01_SCHEMA_VER),
        });
    }
    let profile_tier = decode_profile_tier(cursor.read_u8("truncated profile_tier")?)?;
    let no_fast_math = cursor.read_u8("truncated no_fast_math")?;
    if no_fast_math != 1 {
        return Err(ShaderPackError::FastMathForbidden);
    }

    let compiler_ver = cursor.read_clean_string(
        MAX_COMPILER_VER_BYTES,
        "compiler_ver exceeds maximum byte limit",
        "truncated compiler_ver",
        "compiler_ver is not valid UTF-8",
    )?;
    let source_blake3 = cursor.read_array::<DIGEST_LEN>("truncated source_blake3")?;
    let cost_receipt = read_and_validate_cost(&mut cursor, profile_tier)?;
    let uniforms = read_uniforms(&mut cursor, cost_receipt.uniform_bytes)?;
    let targets = read_targets(&mut cursor)?;

    if !cursor.is_empty() {
        return Err(ShaderPackError::TrailingGarbage);
    }

    Ok(SrxShaderPackBinary {
        schema_ver,
        compiler_ver,
        profile_tier,
        no_fast_math: true,
        source_blake3,
        cost_receipt,
        uniforms,
        targets,
        pack_blake3,
    })
}
