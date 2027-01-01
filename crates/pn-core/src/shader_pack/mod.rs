//! Pure-data `SrxShaderPack` (`EnvelopeV1`) structural parser and static-cap validator.
//!
//! Cryptographic verification (BLAKE3 digests and Ed25519 signatures) stays at the host or
//! leaf crate seam. This module performs zero I/O, zero unsafe code, and zero crypto.

use core::fmt;

mod binary;
mod json;

pub use binary::{
    CANONICAL_SHADER_TARGETS, MAX_COMPILER_VER_BYTES, MAX_SRXSPK01_PACK_BYTES,
    MAX_TARGET_MODEL_BYTES, MAX_UNIFORM_STR_BYTES, MAX_UNIFORMS, SRXSPK01_MAGIC,
    SRXSPK01_SCHEMA_VER, ShaderPackTargetSlice, ShaderPackUniform, SrxShaderPackBinary,
    canonical_target_model, parse_srxspk01_pack,
};
pub use json::parse_envelope_v1_metadata;

/// Maximum accepted byte length of an `EnvelopeV1` JSON document (`80 KiB`).
pub const MAX_ENVELOPE_JSON_BYTES: usize = 80 * 1024;

/// Maximum accepted JSON nesting depth for `EnvelopeV1` metadata.
pub const MAX_ENVELOPE_JSON_DEPTH: usize = 16;

/// Frozen `Shulni-FX` `EnvelopeV1` schema version.
pub const SHADER_SCHEMA_VER: u32 = 1;

/// Maximum shader source byte length (`16 KiB`).
pub const MAX_SOURCE_BYTES: u32 = 16_384;

/// Maximum weighted IR operation count per shader stage.
pub const MAX_WEIGHTED_IR_OPS: u32 = 256;

/// Maximum texture samples allowed in `Layer0BgV1`.
pub const MAX_LAYER0_TEXTURE_SAMPLES: u32 = 0;

/// Maximum texture samples allowed in `BuiltinPostFxV1`.
pub const MAX_BUILTIN_TEXTURE_SAMPLES: u32 = 8;

/// Maximum uniform buffer size in bytes.
pub const MAX_UNIFORM_BYTES: u32 = 256;

/// Maximum local scratch size in bytes.
pub const MAX_LOCAL_BYTES: u32 = 1_024;

/// Maximum compiled shader payload size in bytes (`64 KiB`).
pub const MAX_PAYLOAD_BYTES: u32 = 65_536;

/// Maximum static loop trip count per loop.
pub const MAX_LOOP_TRIP: u32 = 16;

/// Expected byte length of a lowercase hex-encoded BLAKE3 digest.
pub const BLAKE3_HEX_LEN: usize = 64;

/// Static security and cost profile tier for a shader pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShaderProfileTier {
    /// Background layer shader (`0` texture samples allowed).
    Layer0BgV1,
    /// Built-in post-processing effect (`<= 8` texture samples allowed).
    BuiltinPostFxV1,
}

/// Target shader IR or backend format bundled inside a shader pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShaderTargetKind {
    /// WebGPU Shading Language (`wgsl`).
    Wgsl,
    /// Metal Shading Language (`msl`).
    Msl,
    /// Direct3D High-Level Shader Language (`hlsl`).
    HlslSm5,
    /// Vulkan SPIR-V binary module (`spv`).
    Spirv,
}

/// Verified static cost metrics extracted from an `EnvelopeV1` receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderCostReceipt {
    /// Shader source size in bytes.
    pub source_bytes: u32,
    /// Weighted IR operation count.
    pub weighted_ir_ops: u32,
    /// Static texture sample count.
    pub texture_samples: u32,
    /// Uniform buffer footprint in bytes.
    pub uniform_bytes: u32,
    /// Local variable footprint in bytes.
    pub local_bytes: u32,
    /// Compiled payload size in bytes.
    pub payload_bytes: u32,
    /// Maximum static loop trip count.
    pub max_loop_trip: u32,
}

/// Structural metadata view parsed from an `SrxShaderPack` `EnvelopeV1` manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderPackManifestView {
    /// Schema version (must equal [`SHADER_SCHEMA_VER`]).
    pub schema_ver: u32,
    /// Profile tier enforcing static texture-sample limits.
    pub profile_tier: ShaderProfileTier,
    /// Compiled backend target kind.
    pub target_kind: ShaderTargetKind,
    /// Disables fast-math relaxations when `true`.
    pub no_fast_math: bool,
    /// Lowercase 64-hex-char BLAKE3 digest of shader source.
    pub source_blake3: String,
    /// Lowercase 64-hex-char BLAKE3 digest of compiled payload.
    pub payload_blake3: String,
    /// Static cost receipt bounds.
    pub cost: ShaderCostReceipt,
}

/// Fail-closed validation or parsing error for `SrxShaderPack` `EnvelopeV1` metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderPackError {
    /// Input JSON exceeded [`MAX_ENVELOPE_JSON_BYTES`].
    EnvelopeTooLarge { len: usize, max: usize },
    /// Input bytes did not match strict JSON syntax.
    InvalidJson(&'static str),
    /// JSON object or array nesting exceeded [`MAX_ENVELOPE_JSON_DEPTH`].
    NestingDepthExceeded { max: usize },
    /// A JSON object contained a duplicate key.
    DuplicateKey,
    /// Extra non-whitespace bytes followed the root JSON object.
    TrailingGarbage,
    /// A JSON string contained an invalid escape sequence or lone surrogate.
    InvalidEscape,
    /// A JSON number was non-finite (e.g. `1e999`, `NaN`, `Infinity`).
    NonFiniteNumber,
    /// A JSON integer exceeded `u32` range.
    IntegerOverflow(&'static str),
    /// A JSON string or token contained disallowed control or BiDi Unicode characters.
    UnsafeUnicode,
    /// A required manifest field was absent.
    MissingField(&'static str),
    /// A manifest field had an unexpected JSON value type.
    InvalidFieldType(&'static str),
    /// `schema_ver` did not equal [`SHADER_SCHEMA_VER`].
    InvalidSchemaVersion { found: u32, expected: u32 },
    /// `profile_tier` did not match a known tier.
    InvalidProfileTier,
    /// `target_kind` did not match a known backend target.
    InvalidTargetKind,
    /// `no_fast_math` was `false`.
    FastMathForbidden,
    /// A BLAKE3 digest was not 64 lowercase hexadecimal characters.
    InvalidBlake3Digest(&'static str),
    /// `source_bytes` exceeded [`MAX_SOURCE_BYTES`].
    SourceBytesExceeded { found: u32, max: u32 },
    /// `weighted_ir_ops` exceeded [`MAX_WEIGHTED_IR_OPS`].
    WeightedIrOpsExceeded { found: u32, max: u32 },
    /// `texture_samples` exceeded the limit for `tier`.
    TextureSamplesExceeded {
        tier: ShaderProfileTier,
        found: u32,
        max: u32,
    },
    /// `uniform_bytes` exceeded [`MAX_UNIFORM_BYTES`].
    UniformBytesExceeded { found: u32, max: u32 },
    /// `local_bytes` exceeded [`MAX_LOCAL_BYTES`].
    LocalBytesExceeded { found: u32, max: u32 },
    /// `payload_bytes` exceeded [`MAX_PAYLOAD_BYTES`].
    PayloadBytesExceeded { found: u32, max: u32 },
    /// `max_loop_trip` exceeded [`MAX_LOOP_TRIP`].
    LoopTripExceeded { found: u32, max: u32 },
    /// Shader installation was refused while the graphics boot sentinel is quarantined.
    BootSentinelQuarantined,
    /// `SRXSPK01` binary pack framing or invariant check failed.
    InvalidPackBinary(&'static str),
}

impl fmt::Display for ShaderPackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvelopeTooLarge { len, max } => {
                write!(f, "envelope JSON too large ({len} > {max} bytes)")
            }
            Self::InvalidJson(msg) => write!(f, "invalid envelope JSON: {msg}"),
            Self::NestingDepthExceeded { max } => {
                write!(f, "envelope JSON nesting exceeds depth {max}")
            }
            Self::DuplicateKey => f.write_str("duplicate key in envelope JSON object"),
            Self::TrailingGarbage => f.write_str("trailing bytes after root envelope JSON value"),
            Self::InvalidEscape => f.write_str("invalid escape sequence in envelope JSON string"),
            Self::NonFiniteNumber => f.write_str("non-finite JSON number"),
            Self::IntegerOverflow(field) => {
                write!(f, "integer overflow for envelope field '{field}'")
            }
            Self::UnsafeUnicode => f.write_str("unsafe control or BiDi Unicode in envelope JSON"),
            Self::MissingField(field) => write!(f, "missing required envelope field '{field}'"),
            Self::InvalidFieldType(field) => write!(f, "invalid type for envelope field '{field}'"),
            Self::InvalidSchemaVersion { found, expected } => {
                write!(
                    f,
                    "invalid shader schema version {found} (expected {expected})"
                )
            }
            Self::InvalidProfileTier => f.write_str("invalid shader profile_tier value"),
            Self::InvalidTargetKind => f.write_str("invalid shader target_kind value"),
            Self::FastMathForbidden => f.write_str("no_fast_math must be true"),
            Self::InvalidBlake3Digest(field) => {
                write!(f, "field '{field}' must be 64 lowercase hex characters")
            }
            Self::SourceBytesExceeded { found, max } => {
                write!(f, "source_bytes exceeded ({found} > {max})")
            }
            Self::WeightedIrOpsExceeded { found, max } => {
                write!(f, "weighted_ir_ops exceeded ({found} > {max})")
            }
            Self::TextureSamplesExceeded { tier, found, max } => {
                write!(f, "texture_samples exceeded for {tier:?} ({found} > {max})")
            }
            Self::UniformBytesExceeded { found, max } => {
                write!(f, "uniform_bytes exceeded ({found} > {max})")
            }
            Self::LocalBytesExceeded { found, max } => {
                write!(f, "local_bytes exceeded ({found} > {max})")
            }
            Self::PayloadBytesExceeded { found, max } => {
                write!(f, "payload_bytes exceeded ({found} > {max})")
            }
            Self::LoopTripExceeded { found, max } => {
                write!(f, "max_loop_trip exceeded ({found} > {max})")
            }
            Self::BootSentinelQuarantined => {
                f.write_str("shader pack installation blocked while boot sentinel is quarantined")
            }
            Self::InvalidPackBinary(msg) => write!(f, "invalid SRXSPK01 binary pack: {msg}"),
        }
    }
}

impl core::error::Error for ShaderPackError {}

fn is_lower_hex64(value: &str) -> bool {
    value.len() == BLAKE3_HEX_LEN
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Validates static `Shulni-FX` schema, digest syntax, determinism, and cost limits.
pub fn validate_shader_pack_manifest(view: &ShaderPackManifestView) -> Result<(), ShaderPackError> {
    if view.schema_ver != SHADER_SCHEMA_VER {
        return Err(ShaderPackError::InvalidSchemaVersion {
            found: view.schema_ver,
            expected: SHADER_SCHEMA_VER,
        });
    }
    if !view.no_fast_math {
        return Err(ShaderPackError::FastMathForbidden);
    }
    if !is_lower_hex64(&view.source_blake3) {
        return Err(ShaderPackError::InvalidBlake3Digest("source_blake3"));
    }
    if !is_lower_hex64(&view.payload_blake3) {
        return Err(ShaderPackError::InvalidBlake3Digest("payload_blake3"));
    }

    let cost = view.cost;
    if cost.source_bytes > MAX_SOURCE_BYTES {
        return Err(ShaderPackError::SourceBytesExceeded {
            found: cost.source_bytes,
            max: MAX_SOURCE_BYTES,
        });
    }
    if cost.weighted_ir_ops > MAX_WEIGHTED_IR_OPS {
        return Err(ShaderPackError::WeightedIrOpsExceeded {
            found: cost.weighted_ir_ops,
            max: MAX_WEIGHTED_IR_OPS,
        });
    }

    let max_samples = match view.profile_tier {
        ShaderProfileTier::Layer0BgV1 => MAX_LAYER0_TEXTURE_SAMPLES,
        ShaderProfileTier::BuiltinPostFxV1 => MAX_BUILTIN_TEXTURE_SAMPLES,
    };
    if cost.texture_samples > max_samples {
        return Err(ShaderPackError::TextureSamplesExceeded {
            tier: view.profile_tier,
            found: cost.texture_samples,
            max: max_samples,
        });
    }
    if cost.uniform_bytes > MAX_UNIFORM_BYTES {
        return Err(ShaderPackError::UniformBytesExceeded {
            found: cost.uniform_bytes,
            max: MAX_UNIFORM_BYTES,
        });
    }
    if cost.local_bytes > MAX_LOCAL_BYTES {
        return Err(ShaderPackError::LocalBytesExceeded {
            found: cost.local_bytes,
            max: MAX_LOCAL_BYTES,
        });
    }
    if cost.payload_bytes > MAX_PAYLOAD_BYTES {
        return Err(ShaderPackError::PayloadBytesExceeded {
            found: cost.payload_bytes,
            max: MAX_PAYLOAD_BYTES,
        });
    }
    if cost.max_loop_trip > MAX_LOOP_TRIP {
        return Err(ShaderPackError::LoopTripExceeded {
            found: cost.max_loop_trip,
            max: MAX_LOOP_TRIP,
        });
    }
    Ok(())
}
