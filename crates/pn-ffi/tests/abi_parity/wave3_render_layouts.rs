fn wave3_render_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
    use pn_ffi::wave3::{
        SrxGlyphAtlasPlanOut, SrxGlyphAtlasState, SrxGlyphPageShelf, SrxGlyphShelfAllocOut,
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
}
