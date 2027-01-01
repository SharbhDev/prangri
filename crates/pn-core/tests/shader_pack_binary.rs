use pn_core::shader_pack::{
    CANONICAL_SHADER_TARGETS, MAX_LOCAL_BYTES, MAX_LOOP_TRIP, MAX_PAYLOAD_BYTES, MAX_SOURCE_BYTES,
    MAX_SRXSPK01_PACK_BYTES, MAX_UNIFORM_BYTES, MAX_UNIFORMS, MAX_WEIGHTED_IR_OPS, SRXSPK01_MAGIC,
    SRXSPK01_SCHEMA_VER, ShaderPackError, ShaderProfileTier, ShaderTargetKind,
    canonical_target_model, parse_srxspk01_pack, validate_shader_pack_manifest,
};

struct PackBuilder {
    schema_ver: u16,
    profile_tier: u8,
    no_fast_math: u8,
    compiler_ver: String,
    source_blake3: [u8; 32],
    source_bytes: u32,
    weighted_ir_ops: u32,
    texture_samples: u8,
    uniform_bytes: u32,
    local_bytes: u32,
    max_loop_trip: u8,
    uniforms: Vec<(String, String, u32)>,
    targets: Vec<(u8, String, [u8; 32], Vec<u8>)>,
    trailer: [u8; 32],
    trailing_body: Vec<u8>,
}

fn valid_spirv() -> Vec<u8> {
    let mut out = vec![0x03, 0x02, 0x23, 0x07];
    out.resize(20, 0);
    out
}

impl PackBuilder {
    fn clean(profile: ShaderProfileTier) -> Self {
        let (profile_tier, texture_samples) = match profile {
            ShaderProfileTier::Layer0BgV1 => (0, 0),
            ShaderProfileTier::BuiltinPostFxV1 => (1, 4),
        };
        let targets = vec![
            (
                0,
                "wgsl-1.0".to_owned(),
                [0x11; 32],
                b"@fragment fn fs_main() -> @location(0) vec4<f32> {\n\treturn vec4<f32>(0.0);\n}\n"
                    .to_vec(),
            ),
            (
                1,
                "msl-2.1".to_owned(),
                [0x22; 32],
                b"fragment float4 fs_main() { return float4(0.0); }\n".to_vec(),
            ),
            (
                2,
                "hlsl-5.0".to_owned(),
                [0x33; 32],
                b"float4 fs_main() : SV_Target0 { return float4(0.0, 0.0, 0.0, 1.0); }\n".to_vec(),
            ),
            (3, "spv-1.3".to_owned(), [0x44; 32], valid_spirv()),
        ];
        Self {
            schema_ver: SRXSPK01_SCHEMA_VER,
            profile_tier,
            no_fast_math: 1,
            compiler_ver: "sn-shader 0.0.1".to_owned(),
            source_blake3: [0xAA; 32],
            source_bytes: 128,
            weighted_ir_ops: 64,
            texture_samples,
            uniform_bytes: 32,
            local_bytes: 64,
            max_loop_trip: 4,
            uniforms: vec![("u_time".to_owned(), "f32".to_owned(), 0)],
            targets,
            trailer: [0xEE; 32],
            trailing_body: Vec::new(),
        }
    }

    fn build(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(SRXSPK01_MAGIC);
        out.extend_from_slice(&self.schema_ver.to_le_bytes());
        out.push(self.profile_tier);
        out.push(self.no_fast_math);
        push_str(&mut out, &self.compiler_ver);
        out.extend_from_slice(&self.source_blake3);
        out.extend_from_slice(&self.source_bytes.to_le_bytes());
        out.extend_from_slice(&self.weighted_ir_ops.to_le_bytes());
        out.push(self.texture_samples);
        out.extend_from_slice(&self.uniform_bytes.to_le_bytes());
        out.extend_from_slice(&self.local_bytes.to_le_bytes());
        out.push(self.max_loop_trip);
        let count = u16::try_from(self.uniforms.len()).unwrap_or(u16::MAX);
        out.extend_from_slice(&count.to_le_bytes());
        for (name, ty, offset) in &self.uniforms {
            push_str(&mut out, name);
            push_str(&mut out, ty);
            out.extend_from_slice(&offset.to_le_bytes());
        }
        for (id, model, digest, payload) in &self.targets {
            out.push(*id);
            push_str(&mut out, model);
            out.extend_from_slice(digest);
            let len = u32::try_from(payload.len()).unwrap_or(u32::MAX);
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(payload);
        }
        out.extend_from_slice(&self.trailing_body);
        out.extend_from_slice(&self.trailer);
        out
    }
}

fn push_str(out: &mut Vec<u8>, s: &str) {
    let len = u16::try_from(s.len()).unwrap_or(u16::MAX);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

#[test]
fn clean_roundtrip_both_profiles_and_manifest_views() {
    for profile in [
        ShaderProfileTier::Layer0BgV1,
        ShaderProfileTier::BuiltinPostFxV1,
    ] {
        let raw = PackBuilder::clean(profile).build();
        let Ok(pack) = parse_srxspk01_pack(&raw) else {
            panic!("valid pack must parse");
        };
        assert_eq!(pack.schema_ver, 1);
        assert_eq!(pack.profile_tier, profile);
        assert!(pack.no_fast_math);
        assert_eq!(pack.compiler_ver, "sn-shader 0.0.1");
        assert_eq!(pack.source_blake3, [0xAA; 32]);
        assert_eq!(pack.pack_blake3, [0xEE; 32]);
        assert_eq!(pack.uniforms.len(), 1);
        assert_eq!(pack.uniforms[0].name, "u_time");
        assert_eq!(pack.uniforms[0].ty, "f32");
        assert_eq!(pack.uniforms[0].offset_bytes, 0);
        for kind in CANONICAL_SHADER_TARGETS {
            let slice = pack.target(kind);
            assert_eq!(slice.target, kind);
            assert_eq!(slice.target_model, canonical_target_model(kind));
            let view = pack.as_manifest_view(kind);
            assert_eq!(validate_shader_pack_manifest(&view), Ok(()));
            assert_eq!(view.cost.payload_bytes as usize, slice.payload.len());
            assert_eq!(view.source_blake3, "aa".repeat(32));
        }
    }
}

#[test]
fn rejects_bad_header_size_and_trailing_bytes() {
    let mut bad_magic = PackBuilder::clean(ShaderProfileTier::Layer0BgV1).build();
    bad_magic[0] = b'X';
    assert!(matches!(
        parse_srxspk01_pack(&bad_magic),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut bad_schema = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bad_schema.schema_ver = 2;
    assert_eq!(
        parse_srxspk01_pack(&bad_schema.build()),
        Err(ShaderPackError::InvalidSchemaVersion {
            found: 2,
            expected: 1,
        })
    );

    let mut bad_profile = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bad_profile.profile_tier = 9;
    assert_eq!(
        parse_srxspk01_pack(&bad_profile.build()),
        Err(ShaderPackError::InvalidProfileTier)
    );

    let mut fast_math = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    fast_math.no_fast_math = 0;
    assert_eq!(
        parse_srxspk01_pack(&fast_math.build()),
        Err(ShaderPackError::FastMathForbidden)
    );

    assert!(matches!(
        parse_srxspk01_pack(&[0u8; 43]),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));
    assert!(matches!(
        parse_srxspk01_pack(&vec![0u8; MAX_SRXSPK01_PACK_BYTES + 1]),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut trailing = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    trailing.trailing_body = vec![0x42];
    assert_eq!(
        parse_srxspk01_pack(&trailing.build()),
        Err(ShaderPackError::TrailingGarbage)
    );
}

#[test]
fn rejects_over_budget_cost_receipts() {
    let mut p = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    p.source_bytes = MAX_SOURCE_BYTES + 1;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::SourceBytesExceeded { .. })
    ));

    let mut p = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    p.weighted_ir_ops = MAX_WEIGHTED_IR_OPS + 1;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::WeightedIrOpsExceeded { .. })
    ));

    let mut p = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    p.texture_samples = 1;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::TextureSamplesExceeded { .. })
    ));

    let mut p = PackBuilder::clean(ShaderProfileTier::BuiltinPostFxV1);
    p.texture_samples = 9;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::TextureSamplesExceeded { .. })
    ));

    let mut p = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    p.uniform_bytes = MAX_UNIFORM_BYTES + 1;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::UniformBytesExceeded { .. })
    ));

    let mut p = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    p.local_bytes = MAX_LOCAL_BYTES + 1;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::LocalBytesExceeded { .. })
    ));

    let mut p = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    p.max_loop_trip = MAX_LOOP_TRIP as u8 + 1;
    assert!(matches!(
        parse_srxspk01_pack(&p.build()),
        Err(ShaderPackError::LoopTripExceeded { .. })
    ));
}

#[test]
fn rejects_bad_uniforms_and_unsafe_unicode() {
    let mut dup = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    dup.uniforms
        .push(("u_time".to_owned(), "f32".to_owned(), 4));
    assert!(matches!(
        parse_srxspk01_pack(&dup.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut oob = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    oob.uniforms[0].2 = oob.uniform_bytes;
    assert!(matches!(
        parse_srxspk01_pack(&oob.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut zero_buf = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    zero_buf.uniform_bytes = 0;
    assert!(matches!(
        parse_srxspk01_pack(&zero_buf.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut too_many = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    too_many.uniforms = (0..=MAX_UNIFORMS)
        .map(|i| (format!("u_{i}"), "f32".to_owned(), 0))
        .collect();
    assert!(matches!(
        parse_srxspk01_pack(&too_many.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut bidi_compiler = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bidi_compiler.compiler_ver = "sn-\u{202E}shader".to_owned();
    assert_eq!(
        parse_srxspk01_pack(&bidi_compiler.build()),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let mut bidi_uniform = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bidi_uniform.uniforms[0].0 = "u\u{200B}bad".to_owned();
    assert_eq!(
        parse_srxspk01_pack(&bidi_uniform.build()),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let mut nnbsp_model = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    nnbsp_model.targets[0].1 = "wgsl\u{202F}1".to_owned();
    assert_eq!(
        parse_srxspk01_pack(&nnbsp_model.build()),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let mut empty_compiler = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    empty_compiler.compiler_ver.clear();
    assert!(matches!(
        parse_srxspk01_pack(&empty_compiler.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut empty_name = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    empty_name.uniforms[0].0.clear();
    assert!(matches!(
        parse_srxspk01_pack(&empty_name.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut empty_ty = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    empty_ty.uniforms[0].1.clear();
    assert!(matches!(
        parse_srxspk01_pack(&empty_ty.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));
}

#[test]
fn rejects_bad_targets_payloads_and_spirv_headers() {
    let mut swapped = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    swapped.targets.swap(0, 1);
    assert!(matches!(
        parse_srxspk01_pack(&swapped.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut wrong_model = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    wrong_model.targets[0].1 = "wgsl-2.0".to_owned();
    assert!(matches!(
        parse_srxspk01_pack(&wrong_model.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut empty = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    empty.targets[0].3.clear();
    assert!(matches!(
        parse_srxspk01_pack(&empty.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut oversized = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    oversized.targets[0].3 = vec![b'a'; MAX_PAYLOAD_BYTES as usize + 1];
    assert!(matches!(
        parse_srxspk01_pack(&oversized.build()),
        Err(ShaderPackError::PayloadBytesExceeded { .. })
    ));

    let mut bad_utf8 = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bad_utf8.targets[0].3 = vec![0xFF, 0xFE];
    assert!(matches!(
        parse_srxspk01_pack(&bad_utf8.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut bidi_payload = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bidi_payload.targets[1].3 = "float4 f() { /*\u{202E}*/ return 0; }".as_bytes().to_vec();
    assert_eq!(
        parse_srxspk01_pack(&bidi_payload.build()),
        Err(ShaderPackError::UnsafeUnicode)
    );

    let mut short_spv = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    short_spv.targets[3].3 = vec![0x03, 0x02, 0x23, 0x07, 0, 0, 0, 0];
    assert!(matches!(
        parse_srxspk01_pack(&short_spv.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut unaligned_spv = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    let mut spv = valid_spirv();
    spv.push(0);
    unaligned_spv.targets[3].3 = spv;
    assert!(matches!(
        parse_srxspk01_pack(&unaligned_spv.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));

    let mut bad_magic_spv = PackBuilder::clean(ShaderProfileTier::Layer0BgV1);
    bad_magic_spv.targets[3].3[0] = 0x00;
    assert!(matches!(
        parse_srxspk01_pack(&bad_magic_spv.build()),
        Err(ShaderPackError::InvalidPackBinary(_))
    ));
}

#[test]
fn parses_live_srxspk01_fixture_when_env_set() {
    let Ok(path) = std::env::var("PN_SRXSPK01_FIXTURE") else {
        return;
    };
    let Ok(bytes) = std::fs::read(&path) else {
        panic!("read PN_SRXSPK01_FIXTURE failed for {path}");
    };
    let Ok(pack) = parse_srxspk01_pack(&bytes) else {
        panic!("parse live SRXSPK01 fixture failed");
    };
    assert_eq!(pack.schema_ver, 1);
    assert!(pack.no_fast_math);
    for kind in [
        ShaderTargetKind::Wgsl,
        ShaderTargetKind::Msl,
        ShaderTargetKind::HlslSm5,
        ShaderTargetKind::Spirv,
    ] {
        let view = pack.as_manifest_view(kind);
        assert_eq!(validate_shader_pack_manifest(&view), Ok(()));
        assert!(!pack.target(kind).payload.is_empty());
    }
}
