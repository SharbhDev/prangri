//! Contract tests for `pn_core::shader_pack` (`SrxShaderPack` / `EnvelopeV1`).

use pn_core::shader_pack::{
    MAX_ENVELOPE_JSON_BYTES, MAX_LOCAL_BYTES, MAX_LOOP_TRIP, MAX_PAYLOAD_BYTES, MAX_SOURCE_BYTES,
    MAX_UNIFORM_BYTES, MAX_WEIGHTED_IR_OPS, SHADER_SCHEMA_VER, ShaderCostReceipt, ShaderPackError,
    ShaderPackManifestView, ShaderProfileTier, ShaderTargetKind, parse_envelope_v1_metadata,
    validate_shader_pack_manifest,
};

const SOURCE_HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const PAYLOAD_HEX: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

fn valid_envelope_json(profile: &str, target: &str, texture_samples: u32) -> String {
    format!(
        r#"{{
  "schema_ver": 1,
  "profile_tier": "{profile}",
  "target": "{target}",
  "no_fast_math": true,
  "source_blake3": "{SOURCE_HEX}",
  "payload_blake3": "{PAYLOAD_HEX}",
  "cost_receipt": {{
    "source_bytes": 1024,
    "weighted_ir_ops": 128,
    "texture_samples": {texture_samples},
    "uniform_bytes": 128,
    "local_bytes": 256,
    "payload_bytes": 4096,
    "max_loop_trip": 8
  }}
}}"#
    )
}

fn valid_manifest(tier: ShaderProfileTier, texture_samples: u32) -> ShaderPackManifestView {
    ShaderPackManifestView {
        schema_ver: SHADER_SCHEMA_VER,
        profile_tier: tier,
        target_kind: ShaderTargetKind::Wgsl,
        no_fast_math: true,
        source_blake3: SOURCE_HEX.to_string(),
        payload_blake3: PAYLOAD_HEX.to_string(),
        cost: ShaderCostReceipt {
            source_bytes: MAX_SOURCE_BYTES,
            weighted_ir_ops: MAX_WEIGHTED_IR_OPS,
            texture_samples,
            uniform_bytes: MAX_UNIFORM_BYTES,
            local_bytes: MAX_LOCAL_BYTES,
            payload_bytes: MAX_PAYLOAD_BYTES,
            max_loop_trip: MAX_LOOP_TRIP,
        },
    }
}

#[test]
fn valid_envelope_passes_for_both_profile_tiers() {
    let Ok(layer0) = parse_envelope_v1_metadata(&valid_envelope_json("Layer0BgV1", "wgsl", 0))
    else {
        panic!("valid Layer0BgV1 envelope must pass");
    };
    assert_eq!(layer0.profile_tier, ShaderProfileTier::Layer0BgV1);
    assert_eq!(layer0.target_kind, ShaderTargetKind::Wgsl);
    assert_eq!(layer0.cost.texture_samples, 0);

    let Ok(post_fx) = parse_envelope_v1_metadata(&valid_envelope_json("BuiltinPostFxV1", "spv", 8))
    else {
        panic!("valid BuiltinPostFxV1 envelope must pass");
    };
    assert_eq!(post_fx.profile_tier, ShaderProfileTier::BuiltinPostFxV1);
    assert_eq!(post_fx.target_kind, ShaderTargetKind::Spirv);
    assert_eq!(post_fx.cost.texture_samples, 8);

    // Exact boundary limits also validate cleanly.
    assert!(
        validate_shader_pack_manifest(&valid_manifest(ShaderProfileTier::Layer0BgV1, 0)).is_ok()
    );
    assert!(
        validate_shader_pack_manifest(&valid_manifest(ShaderProfileTier::BuiltinPostFxV1, 8))
            .is_ok()
    );
}

#[test]
fn real_sn_shader_multiline_hlsl_and_base64_payload_derive_bytes() {
    let hlsl_fixture = format!(
        r#"{{
  "schema_ver": 1,
  "compiler_ver": "sn-shader 0.1.0",
  "target_model": "ps_5_0",
  "profile_tier": "Layer0BgV1",
  "target": "hlsl",
  "no_fast_math": true,
  "source_blake3": "{SOURCE_HEX}",
  "payload_blake3": "{PAYLOAD_HEX}",
  "payload_utf8": "float4 main() : SV_Target {{\n\treturn float4(0.0, 0.0, 0.0, 1.0);\r\n}}\n",
  "cost_receipt": {{
    "source_bytes": 64,
    "weighted_ir_ops": 12,
    "texture_samples": 0,
    "uniform_bytes": 16,
    "local_bytes": 0,
    "max_loop_trip": 0
  }}
}}"#
    );
    let Ok(parsed) = parse_envelope_v1_metadata(&hlsl_fixture) else {
        panic!("canonical sn-shader HLSL EnvelopeV1 must pass");
    };
    assert_eq!(parsed.target_kind, ShaderTargetKind::HlslSm5);
    assert_eq!(parsed.cost.payload_bytes, 67);

    // Base64 payload ("hello" -> "aGVsbG8=", 5 bytes decoded) derives exact byte length.
    let b64_fixture = format!(
        r#"{{
  "schema_ver": 1,
  "profile_tier": "BuiltinPostFxV1",
  "target": "spv",
  "no_fast_math": true,
  "source_blake3": "{SOURCE_HEX}",
  "payload_blake3": "{PAYLOAD_HEX}",
  "payload_b64": "aGVs\nbG8=",
  "cost_receipt": {{
    "source_bytes": 16,
    "weighted_ir_ops": 8,
    "texture_samples": 1,
    "uniform_bytes": 0,
    "local_bytes": 0,
    "max_loop_trip": 0
  }}
}}"#
    );
    let Ok(b64_parsed) = parse_envelope_v1_metadata(&b64_fixture) else {
        panic!("canonical sn-shader base64 EnvelopeV1 must pass");
    };
    assert_eq!(b64_parsed.cost.payload_bytes, 5);
}

#[test]
fn invalid_schema_version_and_fast_math_fail() {
    let mut bad_ver = valid_manifest(ShaderProfileTier::Layer0BgV1, 0);
    bad_ver.schema_ver = 2;
    assert_eq!(
        validate_shader_pack_manifest(&bad_ver),
        Err(ShaderPackError::InvalidSchemaVersion {
            found: 2,
            expected: 1,
        })
    );

    let mut bad_math = valid_manifest(ShaderProfileTier::Layer0BgV1, 0);
    bad_math.no_fast_math = false;
    assert_eq!(
        validate_shader_pack_manifest(&bad_math),
        Err(ShaderPackError::FastMathForbidden)
    );
}

#[test]
fn static_cost_caps_are_enforced() {
    let mut bad_ops = valid_manifest(ShaderProfileTier::Layer0BgV1, 0);
    bad_ops.cost.weighted_ir_ops = 257;
    assert_eq!(
        validate_shader_pack_manifest(&bad_ops),
        Err(ShaderPackError::WeightedIrOpsExceeded {
            found: 257,
            max: MAX_WEIGHTED_IR_OPS,
        })
    );

    let layer0_sample = valid_manifest(ShaderProfileTier::Layer0BgV1, 1);
    assert_eq!(
        validate_shader_pack_manifest(&layer0_sample),
        Err(ShaderPackError::TextureSamplesExceeded {
            tier: ShaderProfileTier::Layer0BgV1,
            found: 1,
            max: 0,
        })
    );

    let post_fx_sample = valid_manifest(ShaderProfileTier::BuiltinPostFxV1, 9);
    assert_eq!(
        validate_shader_pack_manifest(&post_fx_sample),
        Err(ShaderPackError::TextureSamplesExceeded {
            tier: ShaderProfileTier::BuiltinPostFxV1,
            found: 9,
            max: 8,
        })
    );

    let mut bad_payload = valid_manifest(ShaderProfileTier::BuiltinPostFxV1, 0);
    bad_payload.cost.payload_bytes = 65_537;
    assert_eq!(
        validate_shader_pack_manifest(&bad_payload),
        Err(ShaderPackError::PayloadBytesExceeded {
            found: 65_537,
            max: MAX_PAYLOAD_BYTES,
        })
    );
}

#[test]
fn invalid_blake3_digests_fail() {
    let mut upper = valid_manifest(ShaderProfileTier::Layer0BgV1, 0);
    upper.source_blake3 = SOURCE_HEX.to_ascii_uppercase();
    assert_eq!(
        validate_shader_pack_manifest(&upper),
        Err(ShaderPackError::InvalidBlake3Digest("source_blake3"))
    );

    let mut short = valid_manifest(ShaderProfileTier::Layer0BgV1, 0);
    short.payload_blake3 = "deadbeef".to_string();
    assert_eq!(
        validate_shader_pack_manifest(&short),
        Err(ShaderPackError::InvalidBlake3Digest("payload_blake3"))
    );

    let mut non_hex = valid_manifest(ShaderProfileTier::Layer0BgV1, 0);
    non_hex.source_blake3 = "g".repeat(64);
    assert_eq!(
        validate_shader_pack_manifest(&non_hex),
        Err(ShaderPackError::InvalidBlake3Digest("source_blake3"))
    );
}

#[test]
fn parser_rejects_flat_cost_keys_and_u32_overflow() {
    let flat_cost = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","source_bytes":10,"cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&flat_cost),
        Err(ShaderPackError::InvalidJson(
            "cost fields must be nested inside cost_receipt"
        ))
    );

    let overflow = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","cost_receipt":{{"source_bytes":4294967296,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&overflow),
        Err(ShaderPackError::IntegerOverflow("source_bytes"))
    );
}

#[test]
fn parser_rejects_duplicate_keys_trailing_garbage_and_oversized_json() {
    let dup = format!(
        r#"{{"schema_ver":1,"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&dup),
        Err(ShaderPackError::DuplicateKey)
    );

    let trailing = format!("{} trailing", valid_envelope_json("Layer0BgV1", "wgsl", 0));
    assert_eq!(
        parse_envelope_v1_metadata(&trailing),
        Err(ShaderPackError::TrailingGarbage)
    );

    let oversized = " ".repeat(MAX_ENVELOPE_JSON_BYTES + 1);
    assert_eq!(
        parse_envelope_v1_metadata(&oversized),
        Err(ShaderPackError::EnvelopeTooLarge {
            len: MAX_ENVELOPE_JSON_BYTES + 1,
            max: MAX_ENVELOPE_JSON_BYTES,
        })
    );
}

#[test]
fn parser_rejects_bad_escapes_bidi_nnbsp_non_finite_and_deep_nesting() {
    let bad_escape = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","compiler_ver":"\x41","cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&bad_escape),
        Err(ShaderPackError::InvalidEscape)
    );

    let bidi = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","compiler_ver":"ok\u202e","cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&bidi),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let nnbsp = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","target_model":"ps\u202f5","cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&nnbsp),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let meta_newline = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","compiler_ver":"line1\nline2","cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&meta_newline),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let non_finite = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","extra":1e999,"cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&non_finite),
        Err(ShaderPackError::NonFiniteNumber)
    );

    let mut deep = String::new();
    for _ in 0..17 {
        deep.push('[');
    }
    deep.push('0');
    for _ in 0..17 {
        deep.push(']');
    }
    let nested = format!(
        r#"{{"schema_ver":1,"profile_tier":"Layer0BgV1","target":"wgsl","no_fast_math":true,"source_blake3":"{SOURCE_HEX}","payload_blake3":"{PAYLOAD_HEX}","extra":{deep},"cost_receipt":{{"source_bytes":1,"weighted_ir_ops":1,"texture_samples":0,"uniform_bytes":0,"local_bytes":0,"payload_bytes":1,"max_loop_trip":1}}}}"#
    );
    assert_eq!(
        parse_envelope_v1_metadata(&nested),
        Err(ShaderPackError::NestingDepthExceeded { max: 16 })
    );
}
