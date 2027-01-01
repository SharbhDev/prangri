fn wave3_render_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
    use pn_ffi::wave3::{
        SrxGlyphAtlasPlanOut, SrxGlyphAtlasState, SrxGlyphPageShelf, SrxGlyphShelfAllocOut,
        SrxOpticalFootprintOut, SrxOpticalPassPlanOut, SrxOpticalPipelineState,
        SrxOpticalScissorOut,
    };
    m.insert(
        "srx_glyph_atlas__GlyphPageShelf_t",
        StructLayout {
            size: size_of::<SrxGlyphPageShelf>(),
            offsets: &[
                (
                    "last_used_epoch",
                    offset_of!(SrxGlyphPageShelf, last_used_epoch),
                ),
                ("entry_count", offset_of!(SrxGlyphPageShelf, entry_count)),
                ("cursor_x", offset_of!(SrxGlyphPageShelf, cursor_x)),
                ("row_y", offset_of!(SrxGlyphPageShelf, row_y)),
                ("shelf_h", offset_of!(SrxGlyphPageShelf, shelf_h)),
                ("allocated", offset_of!(SrxGlyphPageShelf, allocated)),
                ("pinned", offset_of!(SrxGlyphPageShelf, pinned)),
                ("pad0", offset_of!(SrxGlyphPageShelf, pad0)),
            ],
        },
    );
    m.insert(
        "srx_glyph_atlas__GlyphShelfAllocOut_t",
        StructLayout {
            size: size_of::<SrxGlyphShelfAllocOut>(),
            offsets: &[
                ("x", offset_of!(SrxGlyphShelfAllocOut, x)),
                ("y", offset_of!(SrxGlyphShelfAllocOut, y)),
                ("ok", offset_of!(SrxGlyphShelfAllocOut, ok)),
                ("pad0", offset_of!(SrxGlyphShelfAllocOut, pad0)),
                ("pad1", offset_of!(SrxGlyphShelfAllocOut, pad1)),
                ("pad2", offset_of!(SrxGlyphShelfAllocOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_glyph_atlas__GlyphAtlasPlanOut_t",
        StructLayout {
            size: size_of::<SrxGlyphAtlasPlanOut>(),
            offsets: &[
                ("x", offset_of!(SrxGlyphAtlasPlanOut, x)),
                ("y", offset_of!(SrxGlyphAtlasPlanOut, y)),
                ("status", offset_of!(SrxGlyphAtlasPlanOut, status)),
                ("action", offset_of!(SrxGlyphAtlasPlanOut, action)),
                ("page", offset_of!(SrxGlyphAtlasPlanOut, page)),
                ("pinned", offset_of!(SrxGlyphAtlasPlanOut, pinned)),
                (
                    "evicted_page",
                    offset_of!(SrxGlyphAtlasPlanOut, evicted_page),
                ),
                ("pad0", offset_of!(SrxGlyphAtlasPlanOut, pad0)),
                ("pad1", offset_of!(SrxGlyphAtlasPlanOut, pad1)),
                ("pad2", offset_of!(SrxGlyphAtlasPlanOut, pad2)),
                (
                    "expected_bytes",
                    offset_of!(SrxGlyphAtlasPlanOut, expected_bytes),
                ),
            ],
        },
    );
    m.insert(
        "srx_glyph_atlas__GlyphAtlasState_t",
        StructLayout {
            size: size_of::<SrxGlyphAtlasState>(),
            offsets: &[
                ("page0", offset_of!(SrxGlyphAtlasState, page0)),
                ("page1", offset_of!(SrxGlyphAtlasState, page1)),
                ("page2", offset_of!(SrxGlyphAtlasState, page2)),
                ("page3", offset_of!(SrxGlyphAtlasState, page3)),
                ("epoch", offset_of!(SrxGlyphAtlasState, epoch)),
                ("evictions", offset_of!(SrxGlyphAtlasState, evictions)),
                ("max_pages", offset_of!(SrxGlyphAtlasState, max_pages)),
                ("pad0", offset_of!(SrxGlyphAtlasState, pad0)),
                ("pad1", offset_of!(SrxGlyphAtlasState, pad1)),
                ("pad2", offset_of!(SrxGlyphAtlasState, pad2)),
                ("pad3", offset_of!(SrxGlyphAtlasState, pad3)),
            ],
        },
    );
    m.insert(
        "srx_optical__OpticalScissorOut_t",
        StructLayout {
            size: size_of::<SrxOpticalScissorOut>(),
            offsets: &[
                ("x", offset_of!(SrxOpticalScissorOut, x)),
                ("y", offset_of!(SrxOpticalScissorOut, y)),
                ("width", offset_of!(SrxOpticalScissorOut, width)),
                ("height", offset_of!(SrxOpticalScissorOut, height)),
                ("valid", offset_of!(SrxOpticalScissorOut, valid)),
                ("pad0", offset_of!(SrxOpticalScissorOut, pad0)),
                ("pad1", offset_of!(SrxOpticalScissorOut, pad1)),
                ("pad2", offset_of!(SrxOpticalScissorOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_optical__OpticalFootprintOut_t",
        StructLayout {
            size: size_of::<SrxOpticalFootprintOut>(),
            offsets: &[
                ("total_bytes", offset_of!(SrxOpticalFootprintOut, total_bytes)),
                ("half_w", offset_of!(SrxOpticalFootprintOut, half_w)),
                ("half_h", offset_of!(SrxOpticalFootprintOut, half_h)),
                ("quarter_w", offset_of!(SrxOpticalFootprintOut, quarter_w)),
                ("quarter_h", offset_of!(SrxOpticalFootprintOut, quarter_h)),
                ("ok", offset_of!(SrxOpticalFootprintOut, ok)),
                ("pad0", offset_of!(SrxOpticalFootprintOut, pad0)),
                ("pad1", offset_of!(SrxOpticalFootprintOut, pad1)),
                ("pad2", offset_of!(SrxOpticalFootprintOut, pad2)),
                ("pad3", offset_of!(SrxOpticalFootprintOut, pad3)),
            ],
        },
    );
    m.insert(
        "srx_optical__OpticalPipelineState_t",
        StructLayout {
            size: size_of::<SrxOpticalPipelineState>(),
            offsets: &[
                (
                    "allocated_bytes",
                    offset_of!(SrxOpticalPipelineState, allocated_bytes),
                ),
                (
                    "peak_bytes",
                    offset_of!(SrxOpticalPipelineState, peak_bytes),
                ),
                (
                    "tripped_at_ms",
                    offset_of!(SrxOpticalPipelineState, tripped_at_ms),
                ),
                (
                    "passes_executed",
                    offset_of!(SrxOpticalPipelineState, passes_executed),
                ),
                (
                    "passes_skipped_sealed_safety",
                    offset_of!(SrxOpticalPipelineState, passes_skipped_sealed_safety),
                ),
                (
                    "passes_skipped_policy",
                    offset_of!(SrxOpticalPipelineState, passes_skipped_policy),
                ),
                (
                    "passes_skipped_apca",
                    offset_of!(SrxOpticalPipelineState, passes_skipped_apca),
                ),
                (
                    "passes_skipped_breaker",
                    offset_of!(SrxOpticalPipelineState, passes_skipped_breaker),
                ),
                (
                    "bytes_reclaimed_total",
                    offset_of!(SrxOpticalPipelineState, bytes_reclaimed_total),
                ),
                (
                    "reclaim_count",
                    offset_of!(SrxOpticalPipelineState, reclaim_count),
                ),
                (
                    "breaker_fault_count",
                    offset_of!(SrxOpticalPipelineState, breaker_fault_count),
                ),
                (
                    "faults_recorded",
                    offset_of!(SrxOpticalPipelineState, faults_recorded),
                ),
                (
                    "dormant_purges",
                    offset_of!(SrxOpticalPipelineState, dormant_purges),
                ),
                (
                    "vram_yield_purges",
                    offset_of!(SrxOpticalPipelineState, vram_yield_purges),
                ),
                ("half_w", offset_of!(SrxOpticalPipelineState, half_w)),
                ("half_h", offset_of!(SrxOpticalPipelineState, half_h)),
                ("quarter_w", offset_of!(SrxOpticalPipelineState, quarter_w)),
                ("quarter_h", offset_of!(SrxOpticalPipelineState, quarter_h)),
                (
                    "phase_b_enabled",
                    offset_of!(SrxOpticalPipelineState, phase_b_enabled),
                ),
                (
                    "breaker_tripped",
                    offset_of!(SrxOpticalPipelineState, breaker_tripped),
                ),
                (
                    "breaker_faulted_pass",
                    offset_of!(SrxOpticalPipelineState, breaker_faulted_pass),
                ),
                (
                    "has_tripped_at",
                    offset_of!(SrxOpticalPipelineState, has_tripped_at),
                ),
                (
                    "vram_yield_active",
                    offset_of!(SrxOpticalPipelineState, vram_yield_active),
                ),
                (
                    "wgsl_verified",
                    offset_of!(SrxOpticalPipelineState, wgsl_verified),
                ),
                ("pad0", offset_of!(SrxOpticalPipelineState, pad0)),
                ("pad1", offset_of!(SrxOpticalPipelineState, pad1)),
                ("pad2", offset_of!(SrxOpticalPipelineState, pad2)),
            ],
        },
    );
    m.insert(
        "srx_optical__OpticalPassPlanOut_t",
        StructLayout {
            size: size_of::<SrxOpticalPassPlanOut>(),
            offsets: &[
                (
                    "scratch_bytes",
                    offset_of!(SrxOpticalPassPlanOut, scratch_bytes),
                ),
                (
                    "reclaimed_bytes",
                    offset_of!(SrxOpticalPassPlanOut, reclaimed_bytes),
                ),
                ("scissor_x", offset_of!(SrxOpticalPassPlanOut, scissor_x)),
                ("scissor_y", offset_of!(SrxOpticalPassPlanOut, scissor_y)),
                ("scissor_w", offset_of!(SrxOpticalPassPlanOut, scissor_w)),
                ("scissor_h", offset_of!(SrxOpticalPassPlanOut, scissor_h)),
                ("half_w", offset_of!(SrxOpticalPassPlanOut, half_w)),
                ("half_h", offset_of!(SrxOpticalPassPlanOut, half_h)),
                ("quarter_w", offset_of!(SrxOpticalPassPlanOut, quarter_w)),
                ("quarter_h", offset_of!(SrxOpticalPassPlanOut, quarter_h)),
                ("outcome", offset_of!(SrxOpticalPassPlanOut, outcome)),
                (
                    "skip_reason",
                    offset_of!(SrxOpticalPassPlanOut, skip_reason),
                ),
                ("error_code", offset_of!(SrxOpticalPassPlanOut, error_code)),
                ("pass_id", offset_of!(SrxOpticalPassPlanOut, pass_id)),
                (
                    "fallback_profile",
                    offset_of!(SrxOpticalPassPlanOut, fallback_profile),
                ),
                ("apca_lc", offset_of!(SrxOpticalPassPlanOut, apca_lc)),
                ("pad0", offset_of!(SrxOpticalPassPlanOut, pad0)),
                ("pad1", offset_of!(SrxOpticalPassPlanOut, pad1)),
            ],
        },
    );
}
