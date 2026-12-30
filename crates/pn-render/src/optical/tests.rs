use super::*;

#[test]
fn wgsl_contract_blocks_comment_smuggled_compute_unterminated_and_spoofed_entry_points() {
    let comment_split_compute =
        format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@/*bypass*/compute fn cs() {{}}");
    assert_eq!(
        validate_optical_wgsl_contract(&comment_split_compute),
        Err(OpticalPipelineError::InvalidWgsl)
    );

    let nested_comment_compute =
        format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@/* outer /* inner */ */compute fn cs() {{}}");
    assert_eq!(
        validate_optical_wgsl_contract(&nested_comment_compute),
        Err(OpticalPipelineError::InvalidWgsl)
    );

    let unterminated = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n/* unterminated comment");
    assert_eq!(
        validate_optical_wgsl_contract(&unterminated),
        Err(OpticalPipelineError::InvalidWgsl)
    );

    let spoofed_vertex = "// @vertex\n@fragment fn fs_main() {}";
    assert_eq!(
        validate_optical_wgsl_contract(spoofed_vertex),
        Err(OpticalPipelineError::InvalidWgsl)
    );

    let spoofed_fragment = "/* @fragment */\n@vertex fn vs_main() {}";
    assert_eq!(
        validate_optical_wgsl_contract(spoofed_fragment),
        Err(OpticalPipelineError::InvalidWgsl)
    );
}
