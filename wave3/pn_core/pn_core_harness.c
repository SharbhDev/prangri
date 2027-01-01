#include <stdint.h>
#include <stdio.h>
#include "pn_core.h"

static_assert(sizeof(srx_text_fold__TextFoldOut_t) == 16u, "TextFoldOut size");
static_assert(sizeof(srx_a11y_guard__LocalEditGuardPod_t) == 48u, "LocalEditGuardPod size");
static_assert(sizeof(srx_theme__OklabQ16Pod_t) == 16u, "OklabQ16Pod size");
static_assert(sizeof(srx_theme_pack__ThemePackHeaderOut_t) == 24u, "ThemePackHeaderOut size");

int main(void) {
    /* Self-verifying Shulni package entry points */
    if (sn_core_g12_signals_verify() != 1u) {
        fprintf(stderr, "core_g12_signals_verify failed\n");
        return 1;
    }
    if (sn_core_inv_gui_08_overlay_verify() != 1u) {
        fprintf(stderr, "core_inv_gui_08_overlay_verify failed\n");
        return 1;
    }
    if (sn_core_ver_surf_50_tv_scc_verify() != 1u) {
        fprintf(stderr, "core_ver_surf_50_tv_scc_verify failed\n");
        return 1;
    }
    if (sn_core_fidelity_verify() != 1u) {
        fprintf(stderr, "core_fidelity_verify failed\n");
        return 1;
    }
    if (sn_core_text_fold_verify() != 1u) {
        fprintf(stderr, "core_text_fold_verify failed\n");
        return 1;
    }
    if (sn_text_fold__text_fold_is_combining(0x0301u) == 0u ||
        sn_text_fold__text_fold_is_combining(0x1AB0u) == 0u ||
        sn_text_fold__text_fold_is_combining(0x1DC0u) == 0u ||
        sn_text_fold__text_fold_is_combining(0x20D0u) == 0u ||
        sn_text_fold__text_fold_is_combining(0xFE20u) == 0u ||
        sn_text_fold__text_fold_is_combining((uint32_t)'a') != 0u) {
        fprintf(stderr, "text_fold_is_combining check failed\n");
        return 1;
    }
    srx_text_fold__TextFoldOut_t tf_a = sn_text_fold__text_fold_scalar((uint32_t)'A');
    srx_text_fold__TextFoldOut_t tf_e = sn_text_fold__text_fold_scalar(0x00E9u);
    srx_text_fold__TextFoldOut_t tf_ss = sn_text_fold__text_fold_scalar(0x00DFu);
    srx_text_fold__TextFoldOut_t tf_ffi = sn_text_fold__text_fold_scalar(0xFB03u);
    srx_text_fold__TextFoldOut_t tf_ti = sn_text_fold__text_fold_scalar(0x0130u);
    srx_text_fold__TextFoldOut_t tf_mul = sn_text_fold__text_fold_scalar(0x00D7u);
    if (tf_a.len != 1u || tf_a.c0 != (uint32_t)'a' ||
        tf_e.len != 1u || tf_e.c0 != (uint32_t)'e' ||
        tf_ss.len != 2u || tf_ss.c0 != (uint32_t)'s' || tf_ss.c1 != (uint32_t)'s' ||
        tf_ffi.len != 3u || tf_ffi.c0 != (uint32_t)'f' || tf_ffi.c1 != (uint32_t)'f' || tf_ffi.c2 != (uint32_t)'i' ||
        tf_ti.len != 1u || tf_ti.c0 != (uint32_t)'i' ||
        tf_mul.len != 1u || tf_mul.c0 != 0x00D7u) {
        fprintf(stderr, "text_fold_scalar parity failed\n");
        return 1;
    }
    static const uint16_t want_scrim[24] = {
        8340u, 8600u, 8790u, 8740u, 8850u, 8810u, 10000u, 8490u,
        8880u, 8730u, 8750u, 8730u, 8350u, 8250u, 8710u, 8780u,
        8840u, 8860u, 8730u, 8750u, 8350u, 8960u, 10000u, 10000u
    };
    for (uint8_t idx = 0u; idx < 24u; ++idx) {
        if (sn_fidelity__fidelity_theme_scrim_min_bps(idx) != want_scrim[idx]) {
            fprintf(stderr, "fidelity_theme_scrim_min_bps mismatch at %u\n", (unsigned)idx);
            return 1;
        }
    }
    if (sn_fidelity__fidelity_theme_scrim_min_bps(99u) != 10000u) {
        fprintf(stderr, "fidelity_theme_scrim_min_bps out-of-range failed\n");
        return 1;
    }

    /* Additive VRAM headroom classification and overlay checks */
    srx_fidelity__VramHeadroomPod_t v_none = { 1u, 1u, 10737418240ULL, 2147483648ULL };
    srx_fidelity__VramHeadroomPod_t v_elev = { 1u, 1u, 10737418240ULL, 8589934592ULL };
    srx_fidelity__VramHeadroomPod_t v_crit = { 1u, 1u, 10737418240ULL, 9663676416ULL };
    srx_fidelity__VramHeadroomPod_t v_zero = { 1u, 1u, 0ULL, 9663676416ULL };
    if (sn_fidelity__fidelity_classify_vram_pressure(v_none) != 0u ||
        sn_fidelity__fidelity_classify_vram_pressure(v_zero) != 0u ||
        sn_fidelity__fidelity_classify_vram_pressure(v_elev) != 1u ||
        sn_fidelity__fidelity_classify_vram_pressure(v_crit) != 2u) {
        fprintf(stderr, "fidelity_classify_vram_pressure failed\n");
        return 1;
    }
    srx_fidelity__FidelityStateOut_t v_base = { 0u, 5u, 5u, 0u, 2u, 0u, 8340u, 0u, 0u, 0ULL };
    srx_fidelity__FidelityStateOut_t v_out_elev = sn_fidelity__fidelity_apply_vram_to_state(v_base, v_elev);
    srx_fidelity__FidelityStateOut_t v_out_crit = sn_fidelity__fidelity_apply_vram_to_state(v_base, v_crit);
    if (v_out_elev.effective != 3u || v_out_elev.clamp_mask != 16384u || v_out_elev.backdrop_opaque != 0u ||
        v_out_crit.effective != 2u || v_out_crit.clamp_mask != 16384u || v_out_crit.backdrop_opaque != 1u ||
        v_out_crit.scrim_min_bps != 10000u) {
        fprintf(stderr, "fidelity_apply_vram_to_state failed\n");
        return 1;
    }

    /* Direct C11 host calls on SignalGraph64 (G12) */
    srx_signals__SignalGraph64_t g = sn_signals__signal_graph_new();
    srx_res_u32_signals__SignalErr_t s0 = sn_signals__signal_create(&g, 1u, 100u);
    srx_res_u32_signals__SignalErr_t s1 = sn_signals__signal_create(&g, 2u, 200u);
    srx_res_u32_signals__SignalErr_t s2 = sn_signals__signal_create(&g, 2u, 300u);
    if (s0.is_ok == 0u || s1.is_ok == 0u || s2.is_ok == 0u) {
        fprintf(stderr, "direct signal_create failed\n");
        return 1;
    }
    if (sn_signals__signal_add_dep(&g, s0.data.ok, s0.data.ok).is_ok != 0u) {
        fprintf(stderr, "self-loop must be rejected\n");
        return 1;
    }
    if (sn_signals__signal_add_dep(&g, s1.data.ok, s0.data.ok).is_ok == 0u ||
        sn_signals__signal_add_dep(&g, s2.data.ok, s1.data.ok).is_ok == 0u) {
        fprintf(stderr, "direct signal_add_dep failed\n");
        return 1;
    }
    if (sn_signals__signal_add_dep(&g, s0.data.ok, s2.data.ok).is_ok != 0u) {
        fprintf(stderr, "2-hop cycle must be rejected\n");
        return 1;
    }
    srx_res_u64_signals__SignalErr_t mask = sn_signals__signal_set(&g, s0.data.ok, 101u);
    uint64_t want_mask = (1ULL << s1.data.ok) | (1ULL << s2.data.ok);
    if (mask.is_ok == 0u || mask.data.ok != want_mask) {
        fprintf(stderr, "direct signal_set invalidation mask mismatch\n");
        return 1;
    }
    if (sn_signals__signal_dispose_owner(&g, 2u) != 2u ||
        sn_signals__signal_live_for_owner(&g, 2u) != 0u ||
        sn_signals__signal_get(&g, s1.data.ok).is_ok != 0u) {
        fprintf(stderr, "direct signal_dispose_owner failed\n");
        return 1;
    }

    /* Direct C11 host calls on OverlayStack32 (INV-GUI-08) */
    srx_overlay__OverlayStack32_t os = sn_overlay__overlay_stack_new();
    if (sn_overlay__overlay_push(&os, 10u, 0u, 0u).is_ok == 0u ||
        sn_overlay__overlay_is_webview_occluded(&os) != 0u) {
        fprintf(stderr, "webview alone must not be occluded\n");
        return 1;
    }
    if (sn_overlay__overlay_push(&os, 20u, 3u, 1u).is_ok == 0u ||
        sn_overlay__overlay_push(&os, 30u, 4u, 1u).is_ok == 0u ||
        sn_overlay__overlay_is_webview_occluded(&os) == 0u) {
        fprintf(stderr, "safety modal must occlude webview\n");
        return 1;
    }
    if (sn_overlay__overlay_mount_generation(&os, 10u) != 1u ||
        sn_overlay__overlay_mount_generation(&os, 20u) != 2u ||
        sn_overlay__overlay_mount_generation(&os, 30u) != 3u ||
        sn_overlay__overlay_mount_generation(&os, 999u) != 0u) {
        fprintf(stderr, "overlay_mount_generation mismatch\n");
        return 1;
    }
    srx_res_u64_overlay__OverlayErr_t fo = sn_overlay__overlay_active_focus_owner(&os);
    if (fo.is_ok == 0u || fo.data.ok != 30u) {
        fprintf(stderr, "focus owner must be SafetyModal\n");
        return 1;
    }
    if (sn_overlay__overlay_dismiss(&os, 30u).is_ok != 0u) {
        fprintf(stderr, "overlay_dismiss must reject SafetyModal\n");
        return 1;
    }
    if (sn_overlay__overlay_pop_protected(&os).is_ok != 0u) {
        fprintf(stderr, "overlay_pop_protected must reject SafetyModal\n");
        return 1;
    }
    if (sn_overlay__overlay_set_minimized(&os, 30u, 1u) == 0u ||
        sn_overlay__overlay_is_minimized(&os, 30u) == 0u ||
        sn_overlay__overlay_is_webview_occluded(&os) == 0u) {
        fprintf(stderr, "overlay_set_minimized must keep webview occluded\n");
        return 1;
    }
    fo = sn_overlay__overlay_active_focus_owner(&os);
    if (fo.is_ok == 0u || fo.data.ok != 20u) {
        fprintf(stderr, "minimized SafetyModal must release focus to CommandPalette 20\n");
        return 1;
    }
    if (sn_overlay__overlay_dismiss(&os, 30u).is_ok != 0u) {
        fprintf(stderr, "overlay_dismiss must reject minimized SafetyModal\n");
        return 1;
    }
    fo = sn_overlay__overlay_pop_protected(&os);
    if (fo.is_ok == 0u || fo.data.ok != 20u) {
        fprintf(stderr, "overlay_pop_protected must pop CommandPalette 20 while 30 minimized\n");
        return 1;
    }
    fo = sn_overlay__overlay_restore_minimized_safety_modal(&os);
    if (fo.is_ok == 0u || fo.data.ok != 30u || sn_overlay__overlay_is_minimized(&os, 30u) != 0u) {
        fprintf(stderr, "overlay_restore_minimized_safety_modal failed\n");
        return 1;
    }
    if (sn_overlay__overlay_resolve_safety_modal(&os, 30u).is_ok == 0u) {
        fprintf(stderr, "overlay_resolve_safety_modal failed\n");
        return 1;
    }
    fo = sn_overlay__overlay_active_focus_owner(&os);
    if (fo.is_ok != 0u) {
        fprintf(stderr, "focus owner must be empty after popping 20 and resolving 30\n");
        return 1;
    }
    if (sn_overlay__overlay_mount_generation(&os, 20u) != 0u ||
        sn_overlay__overlay_mount_generation(&os, 30u) != 0u ||
        sn_overlay__overlay_push(&os, 20u, 3u, 1u).is_ok == 0u ||
        sn_overlay__overlay_mount_generation(&os, 20u) != 4u) {
        fprintf(stderr, "overlay_mount_generation monotonic re-push mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on TvGrid16 (VER-SURF-50) */
    srx_res_tv__TvGrid16_tv__TvErr_t tg = sn_tv__tv_grid_new(2u, 2u);
    if (tg.is_ok == 0u) {
        fprintf(stderr, "tv_grid_new failed\n");
        return 1;
    }
    srx_tv__TvGrid16_t grid = tg.data.ok;
    if (sn_tv__tv_grid_add_tile(&grid, 1u, 0u, 0u, 2u, 1u).is_ok == 0u ||
        sn_tv__tv_grid_add_tile(&grid, 2u, 0u, 1u, 1u, 1u).is_ok == 0u ||
        sn_tv__tv_grid_add_tile(&grid, 3u, 1u, 1u, 1u, 1u).is_ok == 0u) {
        fprintf(stderr, "direct tv_grid_add_tile failed\n");
        return 1;
    }
    if (sn_tv__tv_grid_scc_count(&grid) != 1u ||
        sn_tv__tv_grid_is_strongly_connected(&grid) == 0u) {
        fprintf(stderr, "direct tv_grid SCC check failed\n");
        return 1;
    }
    if (sn_tv__tv_grid_update_offline(&grid, 120u) != 3u || grid.focused_id != 1u) {
        fprintf(stderr, "direct tv_grid offline stale focus check failed\n");
        return 1;
    }

    /* Forged next_order fail-closed overflow and live_count underflow hardening */
    srx_overlay__OverlayStack32_t forged_os = sn_overlay__overlay_stack_new();
    forged_os.next_order = UINT64_MAX;
    srx_res_u32_overlay__OverlayErr_t ov_err = sn_overlay__overlay_push(&forged_os, 99u, 1u, 1u);
    if (ov_err.is_ok != 0u ||
        ov_err.data.err != SRX_OVERLAY__OVERLAYERR_OVERLAY__GENERATIONOVERFLOW ||
        forged_os.len != 0u ||
        forged_os.next_order != UINT64_MAX) {
        fprintf(stderr, "overlay next_order overflow must fail closed\n");
        return 1;
    }
    srx_signals__SignalGraph64_t forged_g = sn_signals__signal_graph_new();
    forged_g.live.data[0] = 1u;
    forged_g.owners.data[0] = 7u;
    forged_g.live_count = 0u;
    if (sn_signals__signal_dispose_owner(&forged_g, 7u) != 1u || forged_g.live_count != 0u) {
        fprintf(stderr, "signal dispose live_count underflow guard failed\n");
        return 1;
    }

    if (sn_core_a11y_guard_verify() != 1u) {
        fprintf(stderr, "core_a11y_guard_verify failed\n");
        return 1;
    }
    srx_a11y_guard__LocalEditGuardPod_t lg_ok = {
        3ULL, 3ULL, 1ULL, 1ULL, 1023u, 1u, 1u, 0u, 0u, 0u
    };
    srx_a11y_guard__LocalEditGuardPod_t lg_bad = {
        3ULL, 3ULL, 1ULL, 1ULL, 1024u, 1u, 1u, 0u, 0u, 0u
    };
    if (sn_a11y_guard__validate_local_edit(&lg_ok) == 0u ||
        sn_a11y_guard__validate_local_edit(&lg_bad) != 0u) {
        fprintf(stderr, "direct validate_local_edit mismatch\n");
        return 1;
    }

    if (sn_core_theme_lut_verify() != 1u) {
        fprintf(stderr, "core_theme_lut_verify failed\n");
        return 1;
    }
    if (sn_theme__theme_apca_lc_abs_q16(0xFF000000u, 0xFFFFFFFFu) <= 6553600u ||
        sn_theme__theme_apca_lc_abs_q16(0xFF808080u, 0xFF808080u) != 0u) {
        fprintf(stderr, "direct theme_apca_lc_abs_q16 check failed\n");
        return 1;
    }
    srx_theme__OklabQ16Pod_t bad_lab = sn_theme__theme_simulate_machado_oklab_q16(0xFFFFFFFFu, 99u);
    if (bad_lab.l != 0 || bad_lab.a != 0 || bad_lab.b != 0 || bad_lab.pad != 0u) {
        fprintf(stderr, "theme_simulate_machado_oklab_q16 must fail closed\n");
        return 1;
    }
    srx_theme__OklabQ16Pod_t lab_pass =
        sn_theme__theme_simulate_machado_oklab_q16(0xFF38E8FFu, 0u);
    srx_theme__OklabQ16Pod_t lab_warn =
        sn_theme__theme_simulate_machado_oklab_q16(0xFFFEF08Au, 0u);
    if (sn_theme__theme_oklab_delta_e_q16(lab_pass, lab_warn) < 7864u) {
        fprintf(stderr, "direct theme_oklab_delta_e_q16 separation failed\n");
        return 1;
    }

    if (sn_core_theme_pack_verify() != 1u) {
        fprintf(stderr, "core_theme_pack_verify failed\n");
        return 1;
    }
    if (sn_theme_pack__theme_pack_composite_srgb_bps(0xFFFFFFFFu, 0xFF000000u, 5000u) != 0xFF808080u) {
        fprintf(stderr, "direct theme_pack_composite_srgb_bps check failed\n");
        return 1;
    }
    srx_arr_u8_256_t tp_buf = {{0}};
    if (sn_theme_pack__theme_pack_parse_header_v1(tp_buf, 12u).err_code != 2u ||
        sn_theme_pack__theme_pack_parse_header_v1(tp_buf, 5000u).err_code != 1u) {
        fprintf(stderr, "direct theme_pack_parse_header_v1 error check failed\n");
        return 1;
    }

    printf("OK wave3/pn_core C23 UBSan parity passed\n");
    return 0;
}
