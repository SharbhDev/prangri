#include <stdint.h>
#include <stdio.h>
#include "pn_render.h"

int main(void) {
    if (sn_render_pacer_verify() != 1u) {
        fprintf(stderr, "render_pacer_verify failed\n");
        return 1;
    }
    if (sn_render_native_pacer_verify() != 1u) {
        fprintf(stderr, "render_native_pacer_verify failed\n");
        return 1;
    }
    if (sn_render_failover_verify() != 1u) {
        fprintf(stderr, "render_failover_verify failed\n");
        return 1;
    }
    if (sn_render_tile_cache_verify() != 1u) {
        fprintf(stderr, "render_tile_cache_verify failed\n");
        return 1;
    }
    if (sn_render_sdf_verify() != 1u) {
        fprintf(stderr, "render_sdf_verify failed\n");
        return 1;
    }
    if (sn_render_glyph_atlas_verify() != 1u) {
        fprintf(stderr, "render_glyph_atlas_verify failed\n");
        return 1;
    }
    if (sn_render_optical_verify() != 1u) {
        fprintf(stderr, "render_optical_verify failed\n");
        return 1;
    }
    srx_optical__OpticalPipelineState_t op = sn_optical__optical_pipeline_new();
    (void)sn_optical__optical_pipeline_set_phase_b_enabled(&op, 1u);
    srx_optical__OpticalPassPlanOut_t op_ex = sn_optical__optical_pipeline_plan_pass(
        &op, 320u, 200u, 10, 10, 100u, 80u, 5u, 10000u, 80u, 0u, 1u, 100u);
    if (op_ex.outcome != 0u || op_ex.pass_id != 1u || op.allocated_bytes == 0u) {
        fprintf(stderr, "optical pass execution mismatch\n");
        return 1;
    }
    srx_optical__OpticalFootprintOut_t op_ov =
        sn_optical__optical_quarter_res_footprint(UINT32_MAX, UINT32_MAX);
    if (op_ov.ok != 0u || op_ov.total_bytes != UINT64_MAX) {
        fprintf(stderr, "optical footprint overflow mismatch\n");
        return 1;
    }
    if (sn_optical__optical_pipeline_on_pacing_mode_change(&op, 3u) == 0u ||
        op.allocated_bytes != 0u || op.dormant_purges != 1u) {
        fprintf(stderr, "optical dormant purge mismatch\n");
        return 1;
    }
    srx_glyph_atlas__GlyphAtlasState_t ga = sn_glyph_atlas__glyph_atlas_new(4u);
    srx_glyph_atlas__GlyphAtlasPlanOut_t ga_p0 =
        sn_glyph_atlas__glyph_atlas_plan_insert(&ga, 65u, 8u, 16u, 128u, 0u, 0u, 255u, 0u);
    if (ga_p0.status != 0u || ga_p0.page != 0u || ga_p0.pinned != 1u) {
        fprintf(stderr, "glyph_atlas ASCII pin mismatch\n");
        return 1;
    }
    srx_glyph_atlas__GlyphAtlasPlanOut_t ga_p1 =
        sn_glyph_atlas__glyph_atlas_plan_insert(&ga, 0x4E01u, 512u, 512u, 262144u, 0u, 0u, 255u, 0u);
    (void)sn_glyph_atlas__glyph_atlas_advance_epoch(&ga);
    srx_glyph_atlas__GlyphAtlasPlanOut_t ga_p2 =
        sn_glyph_atlas__glyph_atlas_plan_insert(&ga, 0x4E02u, 512u, 512u, 262144u, 0u, 0u, 255u, 0u);
    (void)sn_glyph_atlas__glyph_atlas_advance_epoch(&ga);
    srx_glyph_atlas__GlyphAtlasPlanOut_t ga_p3 =
        sn_glyph_atlas__glyph_atlas_plan_insert(&ga, 0x4E03u, 512u, 512u, 262144u, 0u, 0u, 255u, 0u);
    (void)sn_glyph_atlas__glyph_atlas_advance_epoch(&ga);
    (void)sn_glyph_atlas__glyph_atlas_touch_page(&ga, 1u);
    (void)sn_glyph_atlas__glyph_atlas_advance_epoch(&ga);
    srx_glyph_atlas__GlyphAtlasPlanOut_t ga_ev =
        sn_glyph_atlas__glyph_atlas_plan_insert(&ga, 0x4E04u, 512u, 512u, 262144u, 0u, 0u, 255u, 0u);
    if (ga_p1.page != 1u || ga_p2.page != 2u || ga_p3.page != 3u ||
        ga_ev.status != 0u || ga_ev.action != 3u || ga_ev.page != 2u ||
        ga_ev.evicted_page != 2u || ga.evictions != 1u) {
        fprintf(stderr, "glyph_atlas LRU eviction mismatch\n");
        return 1;
    }
    ga.max_pages = 250u;
    if (sn_glyph_atlas__glyph_atlas_allocated_pages(&ga) != 4u ||
        sn_glyph_atlas__glyph_atlas_allocated_bytes(&ga) != 1048576u) {
        fprintf(stderr, "glyph_atlas forged max_pages clamp failed\n");
        return 1;
    }
    srx_sdf__SdfRectPod_t sdf_panel = {0, 0, 3840u, 2160u};
    if (sn_sdf__sdf_rounded_rect_q8(1920, 1080, sdf_panel, 192u) >= 0 ||
        sn_sdf__sdf_rounded_rect_q8(0, 0, sdf_panel, 192u) <= 0) {
        fprintf(stderr, "sdf 4k panel sign mismatch\n");
        return 1;
    }
    srx_sdf__SdfRectPod_t sdf_sh = {10, 10, 20u, 20u};
    if (sn_sdf__sdf_evaluate_shadow_coverage(20, 20, sdf_sh, 6u, 4u, 8u, 1u) != 255u ||
        sn_sdf__sdf_evaluate_shadow_coverage(0, 0, sdf_sh, 6u, 4u, 8u, 1u) != 0u) {
        fprintf(stderr, "sdf shadow coverage mismatch\n");
        return 1;
    }
    srx_sdf__SdfRectPod_t sdf_br = {2, 2, 20u, 20u};
    srx_sdf__SdfBlendOut_t sdf_px = sn_sdf__sdf_blend_fill_and_border_pixel(
        0u, 0u, 0u, 255u, 2, 10, sdf_br, 0u, 0x800000FFu, 2u, 0xFFFF0000u, 255u, 1u);
    if (sdf_px.painted != 1u || sdf_px.r != 255u || sdf_px.g != 0u || sdf_px.b != 0u || sdf_px.a != 255u) {
        fprintf(stderr, "sdf blend border mismatch\n");
        return 1;
    }

    srx_pacer__FramePacerState_t p = sn_pacer__pacer_new(1u);
    if (sn_pacer__pacer_interval_us(1u) != 66667u || sn_pacer__pacer_idle_timers(&p) != 0u) {
        fprintf(stderr, "pacer interval or idle_timers mismatch\n");
        return 1;
    }
    sn_pacer__pacer_record_present(&p, 10000u);
    srx_pacer__DeadlineResult_t dl = sn_pacer__pacer_next_deadline_us(&p, 12000u, 1u);
    if (dl.has_deadline == 0u || dl.deadline_us != 76667u) {
        fprintf(stderr, "pacer deadline mismatch\n");
        return 1;
    }
    /* Regression: legacy pacer must not stall on backward clock */
    srx_pacer__DeadlineResult_t dl_reg = sn_pacer__pacer_next_deadline_us(&p, 500u, 1u);
    if (dl_reg.has_deadline == 0u || dl_reg.deadline_us != 500u) {
        fprintf(stderr, "pacer clock regression mismatch\n");
        return 1;
    }
    srx_pacer__NativeFramePacerState_t np = sn_pacer__pacer_native_new(0u, 480000u);
    if (sn_pacer__pacer_native_interval_ns(0u, 480000u) != 2083333u ||
        sn_pacer__pacer_native_idle_timers(&np) != 0u) {
        fprintf(stderr, "native pacer interval or idle_timers mismatch\n");
        return 1;
    }
    sn_pacer__pacer_native_record_present_ns(&np, 10000000u);
    srx_pacer__NativeDeadlineResult_t ndl = sn_pacer__pacer_native_next_deadline_ns(&np, 11000000u, 1u);
    if (ndl.has_deadline == 0u || ndl.deadline_ns != 12083333u) {
        fprintf(stderr, "native pacer deadline mismatch\n");
        return 1;
    }
    srx_pacer__NativeDeadlineResult_t nreg = sn_pacer__pacer_native_next_deadline_ns(&np, 200u, 1u);
    if (nreg.has_deadline == 0u || nreg.deadline_ns != 200u) {
        fprintf(stderr, "native pacer clock regression mismatch\n");
        return 1;
    }

    srx_failover__WebGpuFailoverState_t f = sn_failover__failover_new();
    if (sn_failover__failover_on_no_navigator_gpu(&f) != 1u || f.fallback_reason != 1u || f.session_intact == 0u) {
        fprintf(stderr, "failover no_navigator_gpu mismatch\n");
        return 1;
    }

    srx_cache__TileCache32_t c = sn_cache__tile_cache_new(3u, 90u);
    if (sn_cache__tile_cache_insert(&c, 101u, 30u) == 0u ||
        sn_cache__tile_cache_insert(&c, 102u, 30u) == 0u ||
        sn_cache__tile_cache_insert(&c, 103u, 30u) == 0u ||
        sn_cache__tile_cache_insert(&c, 104u, 30u) == 0u ||
        c.evictions != 1u || c.count != 3u || c.used_bytes != 90u) {
        fprintf(stderr, "tile cache eviction mismatch\n");
        return 1;
    }

    /* Regression: direct-initialized TileCache32 with max_tiles > 32 must clamp safely */
    srx_cache__TileCache32_t c_over = sn_cache__tile_cache_new(32u, 4096u);
    c_over.max_tiles = 64u;
    for (uint32_t k = 1u; k <= 40u; ++k) {
        if (sn_cache__tile_cache_insert(&c_over, (uint64_t)k, 16u) == 0u) {
            fprintf(stderr, "tile_cache_insert clamped insert failed at %u\n", k);
            return 1;
        }
    }
    if (c_over.count != 32u || c_over.evictions != 8u) {
        fprintf(stderr, "tile_cache_insert clamped capacity mismatch\n");
        return 1;
    }

    /* Regression: forged used_bytes resets on empty cache; hits/misses/evictions saturate */
    srx_cache__TileCache32_t c_sat = sn_cache__tile_cache_new(2u, 100u);
    c_sat.used_bytes = UINT32_MAX;
    if (sn_cache__tile_cache_insert(&c_sat, 1u, 40u) == 0u ||
        c_sat.used_bytes != 40u || c_sat.count != 1u) {
        fprintf(stderr, "tile_cache_insert forged used_bytes reset failed\n");
        return 1;
    }
    c_sat.hits = UINT64_MAX;
    c_sat.misses = UINT64_MAX;
    c_sat.evictions = UINT64_MAX;
    if (sn_cache__tile_cache_get(&c_sat, 1u) == 0u || c_sat.hits != UINT64_MAX ||
        sn_cache__tile_cache_get(&c_sat, 999u) != 0u || c_sat.misses != UINT64_MAX ||
        sn_cache__tile_cache_insert(&c_sat, 2u, 40u) == 0u ||
        sn_cache__tile_cache_insert(&c_sat, 3u, 40u) == 0u ||
        c_sat.evictions != UINT64_MAX) {
        fprintf(stderr, "tile_cache counter saturation failed\n");
        return 1;
    }

    printf("OK wave3/pn_render C23 UBSan parity passed\n");
    return 0;
}
