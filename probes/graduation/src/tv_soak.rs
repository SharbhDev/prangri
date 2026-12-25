//! Accelerated headless `72 h` TV kiosk soak harness (`VER-SURF-49`, `VER-SURF-50`).

use std::time::Instant;

use pn_core::{
    Direction, MAX_OLED_SHIFT_PX, NormalizedTileGrid, Rect, SrxDisplayList, TileSlot, oled_shift_px,
};
use pn_sbc::SbcThemeId;
use pn_web::check_tv_soak_slope;
use pn_widgets::TileWallboardWidget;

use crate::{percentile_us, read_proc_vm_rss_bytes};

/// Maximum permitted tick count for `pn-tv-soak`.
pub const MAX_SOAK_TICKS: u32 = 100_000;

/// Frame-time ceiling matching `120 Hz` (`8,333 us`).
pub const BUDGET_120HZ_US: u64 = 8_333;

/// Strict RSS slope ceiling for `TV-72H-SOAK` (`1 MiB`).
pub const TARGET_TV_RSS_SLOPE_BYTES: u64 = 1024 * 1024;

/// Configuration for [`run_tv_soak`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TvSoakConfig {
    pub ticks: u32,
    pub simulated_hours: u32,
    pub viewport_w: u32,
    pub viewport_h: u32,
}

impl Default for TvSoakConfig {
    fn default() -> Self {
        Self {
            ticks: 4_320,
            simulated_hours: 72,
            viewport_w: 1920,
            viewport_h: 1080,
        }
    }
}

/// Deterministic summary emitted by [`run_tv_soak`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TvSoakReport {
    pub ticks: u32,
    pub simulated_hours: u32,
    pub scc_count: usize,
    pub unique_tiles_visited: usize,
    pub total_tiles: usize,
    pub dead_end_events: u64,
    pub oled_violations: u64,
    pub overscan_violations: u64,
    pub paint_errors: u64,
    pub stale_cycles_verified: u64,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
    pub budget_us: u64,
    pub rss_source: &'static str,
    pub rss_delta_bytes: u64,
    pub passed: bool,
}

impl TvSoakReport {
    /// Formats the soak summary as a compact deterministic JSON line.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"mode\":\"accelerated-headless-tv\",\"ticks\":{},\"simulated_hours\":{},\"scc_count\":{},\"unique_tiles_visited\":{},\"total_tiles\":{},\"dead_end_events\":{},\"oled_violations\":{},\"overscan_violations\":{},\"paint_errors\":{},\"stale_cycles_verified\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"budget_us\":{},\"rss_source\":\"{}\",\"rss_delta_bytes\":{},\"passed\":{},\"real_72h_kiosk_soak\":\"pending\"}}",
            self.ticks,
            self.simulated_hours,
            self.scc_count,
            self.unique_tiles_visited,
            self.total_tiles,
            self.dead_end_events,
            self.oled_violations,
            self.overscan_violations,
            self.paint_errors,
            self.stale_cycles_verified,
            self.p50_us,
            self.p95_us,
            self.p99_us,
            self.max_us,
            self.budget_us,
            self.rss_source,
            self.rss_delta_bytes,
            self.passed,
        )
    }
}

/// Runs the accelerated `72 h` TV wallboard soak over an asymmetric `4 x 2` tile grid.
pub fn run_tv_soak(cfg: TvSoakConfig) -> Result<TvSoakReport, String> {
    if cfg.ticks == 0 || cfg.ticks > MAX_SOAK_TICKS {
        return Err(format!(
            "ticks must be in 1..={MAX_SOAK_TICKS}, got {}",
            cfg.ticks
        ));
    }
    if cfg.viewport_w == 0 || cfg.viewport_h == 0 {
        return Err("viewport dimensions must be non-zero".to_owned());
    }

    let tiles = vec![
        TileSlot {
            id: 1,
            col: 0,
            row: 0,
            col_span: 2,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 2,
            col: 2,
            row: 0,
            col_span: 2,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 3,
            col: 0,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 4,
            col: 1,
            row: 1,
            col_span: 2,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 5,
            col: 3,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
    ];
    let total_tiles = tiles.len();
    let grid = NormalizedTileGrid::new(4, 2, tiles).map_err(|e| format!("tv grid init: {e}"))?;
    let scc_count = grid.tarjan_scc_count();
    let strongly_connected = grid.is_strongly_connected();

    let mut wallboard = TileWallboardWidget::new(1, "TV Wallboard Soak", grid);
    let viewport = Rect::new(0, 0, cfg.viewport_w, cfg.viewport_h);
    let safe = TileWallboardWidget::safe_inset_rect(viewport);
    let min_x = i64::from(safe.x) - i64::from(MAX_OLED_SHIFT_PX);
    let min_y = i64::from(safe.y) - i64::from(MAX_OLED_SHIFT_PX);
    let max_x = i64::from(safe.x) + i64::from(safe.width) + i64::from(MAX_OLED_SHIFT_PX);
    let max_y = i64::from(safe.y) + i64::from(safe.height) + i64::from(MAX_OLED_SHIFT_PX);

    let dirs = [
        Direction::Right,
        Direction::Down,
        Direction::Right,
        Direction::Right,
        Direction::Left,
        Direction::Left,
        Direction::Left,
        Direction::Up,
    ];
    let mut visited_mask = 0u32;
    if let Some(id) = wallboard.grid().focused()
        && let Some(bit) = 1u32.checked_shl(id)
    {
        visited_mask |= bit;
    }

    let mut dead_end_events = 0u64;
    let mut oled_violations = 0u64;
    let mut overscan_violations = 0u64;
    let mut paint_errors = 0u64;
    let mut stale_cycles_verified = 0u64;
    let mut samples_us = Vec::with_capacity(cfg.ticks as usize);

    let rss_start = read_proc_vm_rss_bytes();
    for tick in 0..cfg.ticks {
        let start = Instant::now();
        wallboard.advance_oled_tick();
        let (dx, dy) = oled_shift_px(wallboard.oled_tick(), cfg.viewport_w, cfg.viewport_h);
        if !(-MAX_OLED_SHIFT_PX..=MAX_OLED_SHIFT_PX).contains(&dx)
            || !(-MAX_OLED_SHIFT_PX..=MAX_OLED_SHIFT_PX).contains(&dy)
        {
            oled_violations = oled_violations.saturating_add(1);
        }

        let dir = dirs[(tick as usize) % dirs.len()];
        let _ = wallboard.grid_mut().move_focus(dir);
        if let Some(id) = wallboard.grid().focused() {
            if let Some(bit) = 1u32.checked_shl(id) {
                visited_mask |= bit;
            }
        } else {
            dead_end_events = dead_end_events.saturating_add(1);
        }

        if tick % 60 == 0 {
            wallboard.grid_mut().update_offline_duration(120);
            let all_stale = wallboard.grid().tiles().iter().all(|t| t.stale);
            let focus_kept = wallboard.grid().focused().is_some();
            wallboard.grid_mut().update_offline_duration(0);
            let all_fresh = wallboard.grid().tiles().iter().all(|t| !t.stale);
            if all_stale && focus_kept && all_fresh {
                stale_cycles_verified = stale_cycles_verified.saturating_add(1);
            } else {
                dead_end_events = dead_end_events.saturating_add(1);
            }
        }

        for (_, rect) in wallboard.tile_rects(viewport) {
            let rx = i64::from(rect.x);
            let ry = i64::from(rect.y);
            let rx_end = rx + i64::from(rect.width);
            let ry_end = ry + i64::from(rect.height);
            if rx < min_x || ry < min_y || rx_end > max_x || ry_end > max_y {
                overscan_violations = overscan_violations.saturating_add(1);
            }
        }

        let mut list = SrxDisplayList::new();
        match wallboard.paint(viewport, SbcThemeId::PrangriDark, &mut list) {
            Ok(painted) if painted == total_tiles => {}
            _ => paint_errors = paint_errors.saturating_add(1),
        }

        let elapsed_us = start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        samples_us.push(elapsed_us);
    }
    let rss_end = read_proc_vm_rss_bytes();

    samples_us.sort_unstable();
    let p50_us = percentile_us(&samples_us, 50);
    let p95_us = percentile_us(&samples_us, 95);
    let p99_us = percentile_us(&samples_us, 99);
    let max_us = samples_us.last().copied().unwrap_or(0);

    let (rss_source, rss_delta_bytes, rss_ok) = match (rss_start, rss_end) {
        (Some(start_b), Some(end_b)) => {
            let delta = end_b.saturating_sub(start_b);
            let ok = delta <= TARGET_TV_RSS_SLOPE_BYTES
                && check_tv_soak_slope(start_b, end_b, cfg.simulated_hours.max(72));
            ("proc_self_status", delta, ok)
        }
        _ => ("unavailable", 0, true),
    };

    let unique_tiles_visited = visited_mask.count_ones() as usize;
    let passed = scc_count == 1
        && strongly_connected
        && unique_tiles_visited == total_tiles
        && dead_end_events == 0
        && oled_violations == 0
        && overscan_violations == 0
        && paint_errors == 0
        && p99_us < BUDGET_120HZ_US
        && rss_ok;

    Ok(TvSoakReport {
        ticks: cfg.ticks,
        simulated_hours: cfg.simulated_hours,
        scc_count,
        unique_tiles_visited,
        total_tiles,
        dead_end_events,
        oled_violations,
        overscan_violations,
        paint_errors,
        stale_cycles_verified,
        p50_us,
        p95_us,
        p99_us,
        max_us,
        budget_us: BUDGET_120HZ_US,
        rss_source,
        rss_delta_bytes,
        passed,
    })
}
