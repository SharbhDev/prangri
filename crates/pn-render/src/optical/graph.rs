//! Pure-data `Gfx-M2` Two-Plane render graph plan, VRAM accounting, and offscreen pool.

use core::fmt;

/// Maximum ephemeral SDR offscreen pool budget (`48 MiB`).
pub const MAX_OFFSCREEN_POOL_BYTES: u64 = 48 * 1024 * 1024;

/// Maximum display refresh rate (`Hz`) that keeps Dual Kawase blur enabled.
pub const DIRECT_SCANOUT_BLUR_MAX_HZ: u16 = 144;

/// Default idle frame count before eligible offscreen targets enter reclaim.
pub const DEFAULT_IDLE_RETENTION_FRAMES: u16 = 120;

/// Maximum active handles permitted in [`OffscreenPool`].
pub const MAX_OFFSCREEN_HANDLES: usize = 256;

/// Ordered render pass identifiers in the `Gfx-M2` Two-Plane frame graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderPassId {
    /// Optional generative background shader pass.
    BackgroundPass,
    /// Chrome strip and Dual Kawase backdrop blur pass.
    ChromePass,
    /// Primary text, diff, and workspace glyph pass.
    GlyphGridPass,
    /// Non-safety popovers and transient overlays.
    OverlayPass,
    /// Sealed opaque safety approval pass.
    SealedSafetyPass,
}

/// Static policy flags for one pass in [`RenderGraphPlan`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderPassSpec {
    /// Pass identifier.
    pub id: RenderPassId,
    /// Clears target contents when acquired for a frame.
    pub clear_on_acquire: bool,
    /// Clears target explicitly to theme `bg_canvas` to prevent foreign pixel bleed.
    pub clear_to_bg_canvas: bool,
    /// Permits verified user shader execution in this pass.
    pub allows_user_shader: bool,
    /// Enables Dual Kawase blur in this pass.
    pub dual_kawase_enabled: bool,
    /// Clamps output color values to SDR `[0.0, 1.0]`.
    pub sdr_clamped: bool,
    /// Forces fully opaque alpha output (`alpha == 255`).
    pub opaque_forced: bool,
}

/// Immutable five-pass `Gfx-M2` frame plan computed from safety and refresh inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderGraphPlan {
    passes: [RenderPassSpec; 5],
    sealed_safety_active: bool,
    refresh_hz: u16,
}

impl RenderGraphPlan {
    /// Builds a fail-closed five-pass plan from safety, refresh, and opt-in flags.
    #[must_use]
    pub const fn build(
        sealed_safety_active: bool,
        refresh_hz: u16,
        allow_background_shader: bool,
        allow_chrome_blur: bool,
    ) -> Self {
        let background = RenderPassSpec {
            id: RenderPassId::BackgroundPass,
            clear_on_acquire: true,
            clear_to_bg_canvas: sealed_safety_active || !allow_background_shader,
            allows_user_shader: !sealed_safety_active && allow_background_shader,
            dual_kawase_enabled: false,
            sdr_clamped: true,
            opaque_forced: sealed_safety_active,
        };
        let chrome = RenderPassSpec {
            id: RenderPassId::ChromePass,
            clear_on_acquire: true,
            clear_to_bg_canvas: false,
            allows_user_shader: false,
            dual_kawase_enabled: !sealed_safety_active
                && allow_chrome_blur
                && refresh_hz > 0
                && refresh_hz <= DIRECT_SCANOUT_BLUR_MAX_HZ,
            sdr_clamped: true,
            opaque_forced: false,
        };
        let glyph_grid = RenderPassSpec {
            id: RenderPassId::GlyphGridPass,
            clear_on_acquire: true,
            clear_to_bg_canvas: false,
            allows_user_shader: false,
            dual_kawase_enabled: false,
            sdr_clamped: true,
            opaque_forced: false,
        };
        let overlay = RenderPassSpec {
            id: RenderPassId::OverlayPass,
            clear_on_acquire: true,
            clear_to_bg_canvas: false,
            allows_user_shader: false,
            dual_kawase_enabled: false,
            sdr_clamped: true,
            opaque_forced: sealed_safety_active,
        };
        let sealed_safety = RenderPassSpec {
            id: RenderPassId::SealedSafetyPass,
            clear_on_acquire: true,
            clear_to_bg_canvas: false,
            allows_user_shader: false,
            dual_kawase_enabled: false,
            sdr_clamped: true,
            opaque_forced: true,
        };
        Self {
            passes: [background, chrome, glyph_grid, overlay, sealed_safety],
            sealed_safety_active,
            refresh_hz,
        }
    }

    /// Returns ordered specifications for all five frame passes.
    #[must_use]
    pub const fn passes(&self) -> &[RenderPassSpec; 5] {
        &self.passes
    }

    /// Reports whether `SealedSafety` authority is active for this frame.
    #[must_use]
    pub const fn sealed_safety_active(&self) -> bool {
        self.sealed_safety_active
    }

    /// Returns the active display refresh rate in `Hz`.
    #[must_use]
    pub const fn refresh_hz(&self) -> u16 {
        self.refresh_hz
    }

    /// Returns the pass specification for `id`.
    #[must_use]
    pub const fn pass(&self, id: RenderPassId) -> &RenderPassSpec {
        match id {
            RenderPassId::BackgroundPass => &self.passes[0],
            RenderPassId::ChromePass => &self.passes[1],
            RenderPassId::GlyphGridPass => &self.passes[2],
            RenderPassId::OverlayPass => &self.passes[3],
            RenderPassId::SealedSafetyPass => &self.passes[4],
        }
    }
}

/// Split accounting for reclaimable offscreen targets and fixed swapchain buffers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VramAccounting {
    /// Bytes held by reclaimable ephemeral offscreen render targets.
    pub reclaimable_offscreen_bytes: u64,
    /// Bytes reserved for fixed presentation swapchain images.
    pub fixed_swapchain_bytes: u64,
}

impl VramAccounting {
    /// Returns total accounted bytes using saturating addition.
    #[must_use]
    pub const fn total_bytes(&self) -> u64 {
        self.reclaimable_offscreen_bytes
            .saturating_add(self.fixed_swapchain_bytes)
    }
}

/// Tracked allocation record inside [`OffscreenPool`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffscreenHandle {
    /// Monotonic handle identifier.
    pub id: u64,
    /// Allocated byte size.
    pub bytes: u64,
    /// Whether this target has been cleared since the last workspace switch.
    pub cleared_on_acquire: bool,
    /// Whether GPU work referencing this handle still awaits fence completion.
    pub fence_pending: bool,
}

/// Fail-closed error returned by [`OffscreenPool`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffscreenPoolError {
    /// Zero-byte target allocations are rejected.
    ZeroSizeAllocation,
    /// Active handle count reached [`MAX_OFFSCREEN_HANDLES`].
    HandleLimitExceeded { max: usize },
    /// Monotonic handle identifier counter exhausted `u64`.
    HandleIdExhausted,
    /// Allocation would exceed the pool byte cap or overflow `u64`.
    BudgetExceeded {
        requested: u64,
        current: u64,
        max: u64,
    },
    /// Handle identifier was not found in active allocations.
    UnknownHandle(u64),
}

impl fmt::Display for OffscreenPoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroSizeAllocation => f.write_str("offscreen allocation size must exceed zero"),
            Self::HandleLimitExceeded { max } => {
                write!(f, "offscreen handle count limit exceeded ({max})")
            }
            Self::HandleIdExhausted => f.write_str("offscreen handle ID counter exhausted"),
            Self::BudgetExceeded {
                requested,
                current,
                max,
            } => write!(
                f,
                "offscreen pool budget exceeded (current {current} + {requested} > {max} bytes)"
            ),
            Self::UnknownHandle(id) => write!(f, "unknown offscreen pool handle {id}"),
        }
    }
}

impl core::error::Error for OffscreenPoolError {}

/// Bounded offscreen target tracker with short-idle retention and deferred fence reclaim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffscreenPool {
    max_bytes: u64,
    retention_frames: u16,
    idle_frames: u16,
    clear_on_next_acquire: bool,
    next_id: u64,
    allocated_bytes: u64,
    handles: Vec<OffscreenHandle>,
    reclaim_eligible: Vec<u64>,
    deferred_reclaim: Vec<u64>,
}

impl Default for OffscreenPool {
    fn default() -> Self {
        Self::new()
    }
}

impl OffscreenPool {
    /// Creates an empty pool with [`MAX_OFFSCREEN_POOL_BYTES`] and [`DEFAULT_IDLE_RETENTION_FRAMES`].
    #[must_use]
    pub const fn new() -> Self {
        Self::with_limits(MAX_OFFSCREEN_POOL_BYTES, DEFAULT_IDLE_RETENTION_FRAMES)
    }

    /// Creates an empty pool with explicit byte cap and idle retention window.
    #[must_use]
    pub const fn with_limits(max_bytes: u64, retention_frames: u16) -> Self {
        Self {
            max_bytes,
            retention_frames,
            idle_frames: 0,
            clear_on_next_acquire: false,
            next_id: 1,
            allocated_bytes: 0,
            handles: Vec::new(),
            reclaim_eligible: Vec::new(),
            deferred_reclaim: Vec::new(),
        }
    }

    /// Returns total live bytes currently tracked by active handles.
    #[must_use]
    pub const fn allocated_bytes(&self) -> u64 {
        self.allocated_bytes
    }

    /// Returns the pool byte limit.
    #[must_use]
    pub const fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    /// Returns the configured idle retention frame threshold.
    #[must_use]
    pub const fn retention_frames(&self) -> u16 {
        self.retention_frames
    }

    /// Returns consecutive idle frames elapsed since last active frame.
    #[must_use]
    pub const fn idle_frames(&self) -> u16 {
        self.idle_frames
    }

    /// Reports whether the next acquire must clear targets after a workspace switch.
    #[must_use]
    pub const fn clear_on_next_acquire(&self) -> bool {
        self.clear_on_next_acquire
    }

    /// Returns active handle count.
    #[must_use]
    pub fn handle_count(&self) -> usize {
        self.handles.len()
    }

    /// Looks up an active handle by ID.
    #[must_use]
    pub fn handle(&self, id: u64) -> Option<OffscreenHandle> {
        self.handles.iter().copied().find(|h| h.id == id)
    }

    /// Returns handle IDs currently queued for reclaim after idle retention expiry.
    #[must_use]
    pub fn reclaim_eligible_ids(&self) -> &[u64] {
        &self.reclaim_eligible
    }

    /// Returns in-flight handle IDs deferred after a fence timeout.
    #[must_use]
    pub fn deferred_reclaim_ids(&self) -> &[u64] {
        &self.deferred_reclaim
    }

    /// Returns split VRAM accounting with `fixed_swapchain_bytes`.
    #[must_use]
    pub const fn accounting(&self, fixed_swapchain_bytes: u64) -> VramAccounting {
        VramAccounting {
            reclaimable_offscreen_bytes: self.allocated_bytes,
            fixed_swapchain_bytes,
        }
    }

    /// Allocates a tracked offscreen handle under checked byte-cap and handle-count limits.
    pub fn allocate(&mut self, bytes: u64) -> Result<OffscreenHandle, OffscreenPoolError> {
        if bytes == 0 {
            return Err(OffscreenPoolError::ZeroSizeAllocation);
        }
        if self.handles.len() >= MAX_OFFSCREEN_HANDLES {
            return Err(OffscreenPoolError::HandleLimitExceeded {
                max: MAX_OFFSCREEN_HANDLES,
            });
        }
        let next_total =
            self.allocated_bytes
                .checked_add(bytes)
                .ok_or(OffscreenPoolError::BudgetExceeded {
                    requested: bytes,
                    current: self.allocated_bytes,
                    max: self.max_bytes,
                })?;
        if next_total > self.max_bytes {
            return Err(OffscreenPoolError::BudgetExceeded {
                requested: bytes,
                current: self.allocated_bytes,
                max: self.max_bytes,
            });
        }
        let id = self.next_id;
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or(OffscreenPoolError::HandleIdExhausted)?;
        self.next_id = next_id;
        self.allocated_bytes = next_total;
        self.idle_frames = 0;
        self.reclaim_eligible.clear();
        let handle = OffscreenHandle {
            id,
            bytes,
            cleared_on_acquire: true,
            fence_pending: false,
        };
        self.handles.push(handle);
        Ok(handle)
    }

    /// Updates the in-flight fence status of an active handle.
    pub fn set_fence_pending(&mut self, id: u64, pending: bool) -> Result<(), OffscreenPoolError> {
        let Some(handle) = self.handles.iter_mut().find(|h| h.id == id) else {
            return Err(OffscreenPoolError::UnknownHandle(id));
        };
        handle.fence_pending = pending;
        Ok(())
    }

    /// Marks targets for mandatory clear on the next acquire after a workspace switch.
    pub fn on_workspace_switch(&mut self) {
        self.clear_on_next_acquire = true;
        for handle in &mut self.handles {
            handle.cleared_on_acquire = false;
        }
    }

    /// Marks an active handle as cleared for the next frame acquire.
    pub fn mark_acquired(&mut self, id: u64) -> Result<(), OffscreenPoolError> {
        let Some(handle) = self.handles.iter_mut().find(|h| h.id == id) else {
            return Err(OffscreenPoolError::UnknownHandle(id));
        };
        handle.cleared_on_acquire = true;
        self.clear_on_next_acquire = self.handles.iter().any(|h| !h.cleared_on_acquire);
        Ok(())
    }

    /// Resets idle tracking when active rendering resumes.
    pub fn reset_idle(&mut self) {
        self.idle_frames = 0;
        self.reclaim_eligible.clear();
    }

    /// Advances idle retention by one frame.
    ///
    /// Targets stay retained while `idle_frames < retention_frames` to prevent pop-in.
    /// Returns the number of handles newly queued for reclaim.
    pub fn tick_idle_frame(&mut self) -> usize {
        self.idle_frames = self.idle_frames.saturating_add(1);
        if self.idle_frames < self.retention_frames {
            return 0;
        }
        let mut newly_queued = 0usize;
        for handle in &self.handles {
            if !self.reclaim_eligible.contains(&handle.id)
                && !self.deferred_reclaim.contains(&handle.id)
            {
                self.reclaim_eligible.push(handle.id);
                newly_queued = newly_queued.saturating_add(1);
            }
        }
        newly_queued
    }

    /// Moves all in-flight handles (`fence_pending == true`) into `deferred_reclaim`.
    ///
    /// Never frees memory while GPU fences remain pending.
    pub fn on_fence_timeout(&mut self) -> usize {
        let mut deferred = 0usize;
        for handle in &self.handles {
            if handle.fence_pending {
                self.reclaim_eligible.retain(|entry| *entry != handle.id);
                if !self.deferred_reclaim.contains(&handle.id) {
                    self.deferred_reclaim.push(handle.id);
                    deferred = deferred.saturating_add(1);
                }
            }
        }
        deferred
    }

    /// Frees handles whose fence IDs appear in `completed_fence_ids`.
    ///
    /// Handles still pending on uncompleted fences remain allocated to prevent UAF.
    /// Returns the exact sum of bytes freed.
    pub fn reclaim_completed(&mut self, completed_fence_ids: &[u64]) -> u64 {
        let mut freed_bytes = 0u64;
        let mut idx = 0usize;
        while idx < self.handles.len() {
            let id = self.handles[idx].id;
            if completed_fence_ids.contains(&id) {
                let removed = self.handles.swap_remove(idx);
                self.allocated_bytes = self.allocated_bytes.saturating_sub(removed.bytes);
                freed_bytes = freed_bytes.saturating_add(removed.bytes);
                self.reclaim_eligible.retain(|entry| *entry != id);
                self.deferred_reclaim.retain(|entry| *entry != id);
            } else {
                idx += 1;
            }
        }
        freed_bytes
    }

    /// Frees idle-eligible handles that have no pending GPU fence.
    ///
    /// Any eligible handle with `fence_pending == true` moves to `deferred_reclaim`.
    pub fn reclaim_idle(&mut self) -> u64 {
        let eligible = core::mem::take(&mut self.reclaim_eligible);
        let mut freed_bytes = 0u64;
        for id in eligible {
            let Some(pos) = self.handles.iter().position(|h| h.id == id) else {
                continue;
            };
            if self.handles[pos].fence_pending {
                if !self.deferred_reclaim.contains(&id) {
                    self.deferred_reclaim.push(id);
                }
                continue;
            }
            let removed = self.handles.swap_remove(pos);
            self.allocated_bytes = self.allocated_bytes.saturating_sub(removed.bytes);
            freed_bytes = freed_bytes.saturating_add(removed.bytes);
            self.deferred_reclaim.retain(|entry| *entry != id);
        }
        freed_bytes
    }
}
