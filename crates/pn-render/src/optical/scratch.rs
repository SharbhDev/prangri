//! Quarter-res footprint math and the reclaimable `RGBA8` scratch pool.

use pn_core::{OffscreenTargetBudget, Rect};

use super::OpticalPipelineError;

/// Maximum transient GPU/CPU scratch budget allocated for quarter-res modal blur (`16 MiB`).
pub const MAX_OPTICAL_SCRATCH_BYTES: u64 = 16 * 1024 * 1024;

/// Half-res and quarter-res dimensions plus total `RGBA8` scratch byte footprint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuarterResFootprint {
    pub half_dims: (u32, u32),
    pub quarter_dims: (u32, u32),
    pub total_bytes: u64,
}

/// Computes half-res and quarter-res dimensions and checked `RGBA8` scratch byte footprint.
pub fn compute_quarter_res_footprint(
    scissor: Rect,
) -> Result<QuarterResFootprint, OpticalPipelineError> {
    if scissor.width == 0 || scissor.height == 0 {
        return Ok(QuarterResFootprint {
            half_dims: (0, 0),
            quarter_dims: (0, 0),
            total_bytes: 0,
        });
    }
    let half_w = scissor.width.div_ceil(2).max(1);
    let half_h = scissor.height.div_ceil(2).max(1);
    let quarter_w = half_w.div_ceil(2).max(1);
    let quarter_h = half_h.div_ceil(2).max(1);
    let half_bytes = u64::from(half_w)
        .checked_mul(u64::from(half_h))
        .and_then(|px| px.checked_mul(4))
        .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
            requested: u64::MAX,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        })?;
    let quarter_bytes = u64::from(quarter_w)
        .checked_mul(u64::from(quarter_h))
        .and_then(|px| px.checked_mul(4))
        .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
            requested: u64::MAX,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        })?;
    let total_bytes = half_bytes.checked_add(quarter_bytes).ok_or(
        OpticalPipelineError::ScratchBudgetExceeded {
            requested: u64::MAX,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        },
    )?;
    if total_bytes > MAX_OPTICAL_SCRATCH_BYTES {
        return Err(OpticalPipelineError::ScratchBudgetExceeded {
            requested: total_bytes,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        });
    }
    Ok(QuarterResFootprint {
        half_dims: (half_w, half_h),
        quarter_dims: (quarter_w, quarter_h),
        total_bytes,
    })
}

/// Transient quarter-res `RGBA8` scratch pool reclaimed on faults, VRAM yields, and `Dormant0Hz`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalScratchTargets {
    pub(super) half_res: Vec<u8>,
    half_dims: (u32, u32),
    pub(super) quarter_res: Vec<u8>,
    quarter_dims: (u32, u32),
}

impl OpticalScratchTargets {
    /// Creates an empty scratch pool with zero allocated bytes.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            half_res: Vec::new(),
            half_dims: (0, 0),
            quarter_res: Vec::new(),
            quarter_dims: (0, 0),
        }
    }

    /// Returns total live heap capacity in bytes across half- and quarter-res buffers.
    #[must_use]
    pub const fn allocated_capacity_bytes(&self) -> usize {
        self.half_res
            .capacity()
            .saturating_add(self.quarter_res.capacity())
    }

    /// Allocates or reuses scratch buffers for `scissor` under [`MAX_OPTICAL_SCRATCH_BYTES`].
    pub fn ensure_for_scissor(
        &mut self,
        scissor: Rect,
        budget: &mut OffscreenTargetBudget,
    ) -> Result<QuarterResFootprint, OpticalPipelineError> {
        let footprint = compute_quarter_res_footprint(scissor)?;
        if footprint.total_bytes == 0 {
            let _ = self.purge(budget);
            return Ok(footprint);
        }
        let (half_w, half_h) = footprint.half_dims;
        let (quarter_w, quarter_h) = footprint.quarter_dims;
        let total_bytes = footprint.total_bytes;
        let half_len = (half_w as usize)
            .checked_mul(half_h as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
                requested: u64::MAX,
                max: MAX_OPTICAL_SCRATCH_BYTES,
            })?;
        let quarter_len = (quarter_w as usize)
            .checked_mul(quarter_h as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
                requested: u64::MAX,
                max: MAX_OPTICAL_SCRATCH_BYTES,
            })?;

        let prev_half_len = self.half_res.len();
        let prev_quarter_len = self.quarter_res.len();
        let resized = prev_half_len != half_len || prev_quarter_len != quarter_len;
        if resized {
            self.half_res.resize(half_len, 0);
            if half_len < prev_half_len {
                self.half_res.shrink_to_fit();
            }
            self.quarter_res.resize(quarter_len, 0);
            if quarter_len < prev_quarter_len {
                self.quarter_res.shrink_to_fit();
            }
        }
        self.half_dims = (half_w, half_h);
        self.quarter_dims = (quarter_w, quarter_h);

        if resized || budget.allocated_bytes() != total_bytes {
            let _ = budget.reclaim_all();
            budget.allocate(total_bytes);
        }

        Ok(footprint)
    }

    /// Releases physical scratch buffers and returns reclaimed budget bytes.
    pub fn purge(&mut self, budget: &mut OffscreenTargetBudget) -> u64 {
        self.half_res.clear();
        self.half_res.shrink_to_fit();
        self.quarter_res.clear();
        self.quarter_res.shrink_to_fit();
        self.half_dims = (0, 0);
        self.quarter_dims = (0, 0);
        budget.reclaim_all()
    }

    /// Purges transient scratch buffers on `Dormant0Hz` entry.
    pub fn on_dormant_0hz(&mut self, budget: &mut OffscreenTargetBudget) -> u64 {
        self.half_res.clear();
        self.half_res.shrink_to_fit();
        self.quarter_res.clear();
        self.quarter_res.shrink_to_fit();
        self.half_dims = (0, 0);
        self.quarter_dims = (0, 0);
        budget.on_dormant_0hz()
    }
}
