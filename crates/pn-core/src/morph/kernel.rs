//! Allocation-free Wave-3-parity `FidelityPolicyKernel`
//! (`ADR-0011`, mirrors `wave3/pn_core/src/fidelity.sn` bit-for-bit).

use super::{
    COOLDOWN_L1_MS, COOLDOWN_L2_MS, COOLDOWN_L3_MS, EffectiveBackdropPresentation,
    FidelityAdapterKind, FidelityBackdropMode, FidelityClampMask, FidelityControlState,
    FidelityEffectIntent, FidelityHostSnapshot, FidelityMode, FidelityPowerSource,
    FidelityPressureEvent, FidelityProfile, FidelityRemoteKind, FidelityShaderPass,
    FidelityStartupVerdict, FidelityThermalLevel, FidelityTransitionRecord,
    HOST_POLICY_COOLDOWN_MS, HostPolicyCeiling, LatchedBackdropCap, RATE_LIMIT_MS, RefreshRate,
    STEP_UP_CLEAN_ACTIVE_FRAMES, STEP_UP_CLEAN_ACTIVE_MS, TRANSITION_RING_CAP, TierRange,
    TumblingHistogram, WINDOW_DURATION_MS, theme_scrim_min_bps,
};

/// Computes the window-creation latched backdrop capability.
#[must_use]
pub const fn latch_backdrop_cap(
    mode: FidelityBackdropMode,
    refresh_rate: RefreshRate,
    surface_range: TierRange,
) -> LatchedBackdropCap {
    if (surface_range.max as u8) < (FidelityProfile::Balanced as u8) {
        return LatchedBackdropCap::Opaque;
    }
    match mode {
        FidelityBackdropMode::Opaque => LatchedBackdropCap::Opaque,
        FidelityBackdropMode::ScrimOnly => LatchedBackdropCap::ScrimOnly,
        FidelityBackdropMode::Vibrancy => {
            if refresh_rate.is_high_rate_opaque()
                || (surface_range.max as u8) < (FidelityProfile::Layered as u8)
            {
                LatchedBackdropCap::Opaque
            } else {
                LatchedBackdropCap::Vibrancy
            }
        }
        FidelityBackdropMode::Auto => {
            if refresh_rate.is_high_rate_opaque() {
                LatchedBackdropCap::Opaque
            } else if (surface_range.max as u8) >= (FidelityProfile::Layered as u8) {
                LatchedBackdropCap::Vibrancy
            } else {
                LatchedBackdropCap::ScrimOnly
            }
        }
    }
}

fn evaluate_kernel_ceiling(
    snapshot: &FidelityHostSnapshot,
    host_ceiling: Option<HostPolicyCeiling>,
) -> (FidelityProfile, FidelityClampMask) {
    let mut cap = snapshot.surface_range.max;
    let mut mask = FidelityClampMask::NONE;

    if snapshot.software_fallback || snapshot.adapter_kind == FidelityAdapterKind::Software {
        if (FidelityProfile::Solid as u8) < (cap as u8) {
            cap = FidelityProfile::Solid;
        }
        mask.insert(FidelityClampMask::SOFTWARE_BACKEND);
    }

    match snapshot.remote_kind {
        FidelityRemoteKind::Local => {}
        FidelityRemoteKind::Rdp | FidelityRemoteKind::Vnc => {
            if (FidelityProfile::Flat as u8) < (cap as u8) {
                cap = FidelityProfile::Flat;
            }
            mask.insert(FidelityClampMask::REMOTE_SESSION);
        }
        FidelityRemoteKind::Ssh | FidelityRemoteKind::Headless => {
            cap = FidelityProfile::Plain;
            mask.insert(FidelityClampMask::REMOTE_SESSION);
        }
    }

    if snapshot.adapter_kind == FidelityAdapterKind::Headless {
        cap = FidelityProfile::Plain;
        mask.insert(FidelityClampMask::REMOTE_SESSION);
    }

    if snapshot.probe_health.any_unsupported_or_failed() {
        if (FidelityProfile::Balanced as u8) < (cap as u8) {
            cap = FidelityProfile::Balanced;
        }
        mask.insert(FidelityClampMask::PROBE_UNSUPPORTED);
    }

    if snapshot.reduced_motion {
        if (FidelityProfile::Balanced as u8) < (cap as u8) {
            cap = FidelityProfile::Balanced;
        }
        mask.insert(FidelityClampMask::REDUCED_MOTION);
    }

    if snapshot.reduced_transparency {
        if (FidelityProfile::Balanced as u8) < (cap as u8) {
            cap = FidelityProfile::Balanced;
        }
        mask.insert(FidelityClampMask::REDUCED_TRANSPARENCY);
    }

    if snapshot.high_contrast {
        if (FidelityProfile::Flat as u8) < (cap as u8) {
            cap = FidelityProfile::Flat;
        }
        mask.insert(FidelityClampMask::HIGH_CONTRAST);
    }

    if snapshot.true_black_oled {
        if (FidelityProfile::Flat as u8) < (cap as u8) {
            cap = FidelityProfile::Flat;
        }
        mask.insert(FidelityClampMask::TRUE_BLACK_OLED);
    }

    match snapshot.power_source {
        FidelityPowerSource::Ac | FidelityPowerSource::Unknown => {}
        FidelityPowerSource::Battery => {
            if (FidelityProfile::Balanced as u8) < (cap as u8) {
                cap = FidelityProfile::Balanced;
            }
            mask.insert(FidelityClampMask::BATTERY_POWER);
        }
        FidelityPowerSource::LowPowerBattery => {
            if (FidelityProfile::Flat as u8) < (cap as u8) {
                cap = FidelityProfile::Flat;
            }
            mask.insert(FidelityClampMask::LOW_POWER_MODE);
        }
    }

    match snapshot.thermal_level {
        FidelityThermalLevel::Nominal | FidelityThermalLevel::Fair => {}
        FidelityThermalLevel::Serious => {
            if (FidelityProfile::Flat as u8) < (cap as u8) {
                cap = FidelityProfile::Flat;
            }
            mask.insert(FidelityClampMask::THERMAL_PRESSURE);
        }
        FidelityThermalLevel::Critical => {
            if (FidelityProfile::Solid as u8) < (cap as u8) {
                cap = FidelityProfile::Solid;
            }
            mask.insert(FidelityClampMask::THERMAL_PRESSURE);
        }
    }

    if snapshot.memory_pressure {
        if (FidelityProfile::Solid as u8) < (cap as u8) {
            cap = FidelityProfile::Solid;
        }
        mask.insert(FidelityClampMask::MEMORY_PRESSURE);
    }

    if let Some(policy) = host_ceiling {
        if (policy.max_tier as u8) < (cap as u8) {
            cap = policy.max_tier;
        }
        mask.insert(FidelityClampMask::HOST_POLICY);
    }

    let min_floor = snapshot.surface_range.min;
    let effective_cap = if (cap as u8) < (min_floor as u8)
        && !mask.contains(FidelityClampMask::SOFTWARE_BACKEND)
        && !mask.contains(FidelityClampMask::MEMORY_PRESSURE)
        && !mask.contains(FidelityClampMask::REMOTE_SESSION)
        && !mask.contains(FidelityClampMask::THERMAL_PRESSURE)
        && !mask.contains(FidelityClampMask::HOST_POLICY)
    {
        min_floor
    } else {
        cap
    };

    (effective_cap, mask)
}

fn resolve_kernel_backdrop(
    tier: FidelityProfile,
    latched: LatchedBackdropCap,
    snapshot: &FidelityHostSnapshot,
) -> EffectiveBackdropPresentation {
    if (tier as u8) <= (FidelityProfile::Flat as u8)
        || latched == LatchedBackdropCap::Opaque
        || snapshot.software_fallback
        || snapshot.adapter_kind == FidelityAdapterKind::Software
        || snapshot.high_contrast
        || snapshot.true_black_oled
        || snapshot.reduced_transparency
        || snapshot.refresh_rate.is_high_rate_opaque()
    {
        return EffectiveBackdropPresentation::OpaqueOccluded;
    }
    let scrim = theme_scrim_min_bps(snapshot.theme_index);
    if scrim.is_opaque() {
        EffectiveBackdropPresentation::OpaqueOccluded
    } else {
        EffectiveBackdropPresentation::TranslucentWithScrim {
            scrim_min_bps: scrim,
        }
    }
}

const fn is_urgent_mask(mask: FidelityClampMask) -> bool {
    mask.contains(FidelityClampMask::SOFTWARE_BACKEND)
        || mask.contains(FidelityClampMask::MEMORY_PRESSURE)
        || mask.contains(FidelityClampMask::THERMAL_PRESSURE)
        || mask.contains(FidelityClampMask::HIGH_CONTRAST)
        || mask.contains(FidelityClampMask::TRUE_BLACK_OLED)
        || mask.contains(FidelityClampMask::HOST_POLICY)
        || mask.contains(FidelityClampMask::REMOTE_SESSION)
}

const fn kernel_cooldown_for_level(level: u8) -> u64 {
    match level {
        0 => 0,
        1 => COOLDOWN_L1_MS,
        2 => COOLDOWN_L2_MS,
        _ => COOLDOWN_L3_MS,
    }
}

/// Fixed-layout `Copy` adaptive fidelity policy kernel mirroring `wave3/pn_core/src/fidelity.sn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityPolicyKernel {
    snapshot: FidelityHostSnapshot,
    mode: FidelityMode,
    effective: FidelityProfile,
    budget_tier: FidelityProfile,
    clamp_mask: FidelityClampMask,
    host_ceiling: Option<HostPolicyCeiling>,
    latched_backdrop: LatchedBackdropCap,
    histogram: TumblingHistogram,
    window_start_ms: u64,
    ewma_p95_us: u64,
    ewma_initialized: bool,
    last_timestamp_ms: u64,
    last_transition_ms: u64,
    quiescent_wall_ms: u64,
    clean_active_ms: u64,
    clean_active_frames: u32,
    active_cooldown_ms: u64,
    oscillation_level: u8,
    session_latched: bool,
    transitions: [FidelityTransitionRecord; TRANSITION_RING_CAP],
    transition_head: usize,
    transition_len: usize,
    startup_verdict: FidelityStartupVerdict,
}

impl FidelityPolicyKernel {
    /// Initializes a new policy kernel from a host snapshot and monotonic timestamp.
    #[must_use]
    pub fn new(snapshot: FidelityHostSnapshot, now_ms: u64) -> Self {
        let latched_backdrop = latch_backdrop_cap(
            snapshot.backdrop_mode,
            snapshot.refresh_rate,
            snapshot.surface_range,
        );
        let (cap, mut mask) = evaluate_kernel_ceiling(&snapshot, None);
        let requested = snapshot.surface_range.max;
        let effective = if (requested as u8) > (cap as u8) {
            if mask.is_empty() {
                mask.insert(FidelityClampMask::SURFACE_CEILING);
            }
            cap
        } else {
            requested
        };
        let startup_verdict = FidelityStartupVerdict {
            initial_tier: effective,
            clamp_mask: mask,
            latched_backdrop,
            timestamp_ms: now_ms,
        };
        Self {
            snapshot,
            mode: FidelityMode::Auto,
            effective,
            budget_tier: effective,
            clamp_mask: mask,
            host_ceiling: None,
            latched_backdrop,
            histogram: TumblingHistogram::new(),
            window_start_ms: now_ms,
            ewma_p95_us: 0,
            ewma_initialized: false,
            last_timestamp_ms: now_ms,
            last_transition_ms: now_ms,
            quiescent_wall_ms: 0,
            clean_active_ms: 0,
            clean_active_frames: 0,
            active_cooldown_ms: 0,
            oscillation_level: 0,
            session_latched: false,
            transitions: [FidelityTransitionRecord::EMPTY; TRANSITION_RING_CAP],
            transition_head: 0,
            transition_len: 0,
            startup_verdict,
        }
    }

    fn advance_clock(&mut self, now_ms: u64) -> u64 {
        if now_ms < self.last_timestamp_ms {
            self.last_timestamp_ms = now_ms;
            self.window_start_ms = now_ms;
            self.last_transition_ms = now_ms;
            return 0;
        }
        let dt = now_ms.saturating_sub(self.last_timestamp_ms);
        self.last_timestamp_ms = now_ms;
        self.quiescent_wall_ms = self.quiescent_wall_ms.saturating_add(dt);
        dt
    }

    fn record_transition(
        &mut self,
        from: FidelityProfile,
        to: FidelityProfile,
        mask: FidelityClampMask,
        now_ms: u64,
        urgent_bypass: bool,
    ) {
        let rec = FidelityTransitionRecord {
            from,
            to,
            clamp_mask: mask,
            timestamp_ms: now_ms,
            urgent_bypass,
        };
        let slot = (self.transition_head + self.transition_len) % TRANSITION_RING_CAP;
        if self.transition_len < TRANSITION_RING_CAP {
            self.transitions[slot] = rec;
            self.transition_len += 1;
        } else {
            self.transitions[self.transition_head] = rec;
            self.transition_head = (self.transition_head + 1) % TRANSITION_RING_CAP;
        }
        self.last_transition_ms = now_ms;
    }

    fn recompute(&mut self, now_ms: u64, bypass_rate_limit: bool) -> FidelityControlState {
        let requested = match self.mode {
            FidelityMode::Auto => self.snapshot.surface_range.max,
            FidelityMode::Pinned(tier) => tier,
        };
        let (cap, mut mask) = evaluate_kernel_ceiling(&self.snapshot, self.host_ceiling);
        let mut target = requested;

        if (target as u8) > (cap as u8) {
            if mask.is_empty() {
                mask.insert(FidelityClampMask::SURFACE_CEILING);
            }
            target = cap;
        } else if (target as u8) > (self.snapshot.surface_range.max as u8) {
            mask.insert(FidelityClampMask::SURFACE_CEILING);
            target = self.snapshot.surface_range.max;
        }

        if matches!(self.mode, FidelityMode::Auto) && (self.budget_tier as u8) < (target as u8) {
            target = self.budget_tier;
            mask.insert(FidelityClampMask::FRAME_BUDGET);
        }

        if (target as u8) < (self.snapshot.surface_range.min as u8)
            && !mask.contains(FidelityClampMask::SOFTWARE_BACKEND)
            && !mask.contains(FidelityClampMask::MEMORY_PRESSURE)
            && !mask.contains(FidelityClampMask::REMOTE_SESSION)
            && !mask.contains(FidelityClampMask::THERMAL_PRESSURE)
            && !mask.contains(FidelityClampMask::HOST_POLICY)
        {
            target = self.snapshot.surface_range.min;
        }

        let prev = self.effective;
        let urgent = bypass_rate_limit || ((target as u8) < (prev as u8) && is_urgent_mask(mask));
        let elapsed_since_tx = now_ms.saturating_sub(self.last_transition_ms);

        if target != prev && (urgent || elapsed_since_tx >= RATE_LIMIT_MS) {
            self.effective = target;
            self.record_transition(prev, target, mask, now_ms, urgent);
        }
        self.clamp_mask = mask;
        self.state()
    }

    /// Updates user-requested [`FidelityMode`] (`Auto` or `Pinned(tier)`).
    pub fn set_mode(&mut self, mode: FidelityMode, now_ms: u64) -> FidelityControlState {
        let _ = self.advance_clock(now_ms);
        self.mode = mode;
        if let FidelityMode::Pinned(tier) = mode {
            self.budget_tier = tier;
        }
        self.recompute(now_ms, true)
    }

    /// Replaces the host capability snapshot while preserving `latched_backdrop`.
    pub fn update_snapshot(
        &mut self,
        snapshot: FidelityHostSnapshot,
        now_ms: u64,
    ) -> FidelityControlState {
        let _ = self.advance_clock(now_ms);
        self.snapshot = snapshot;
        self.recompute(now_ms, false)
    }

    /// Applies an external pressure update with `0 ms` downward bypass and zero backoff churn.
    pub fn apply_external_pressure(
        &mut self,
        event: FidelityPressureEvent,
        now_ms: u64,
    ) -> FidelityControlState {
        let _ = self.advance_clock(now_ms);
        let prev_host_ceiling = self.host_ceiling;

        if event.software_fallback {
            self.snapshot.software_fallback = true;
        }
        if event.memory_pressure {
            self.snapshot.memory_pressure = true;
        }
        if let Some(thermal) = event.thermal_level {
            self.snapshot.thermal_level = thermal;
        }
        if let Some(power) = event.power_source {
            self.snapshot.power_source = power;
        }
        if event.pressure_active {
            if let Some(ceiling) = event.host_ceiling {
                self.host_ceiling = Some(ceiling);
                if prev_host_ceiling.is_none() && self.active_cooldown_ms < HOST_POLICY_COOLDOWN_MS
                {
                    self.active_cooldown_ms = HOST_POLICY_COOLDOWN_MS;
                }
                self.quiescent_wall_ms = 0;
                self.clean_active_ms = 0;
                self.clean_active_frames = 0;
            }
        } else if event.host_ceiling.is_some() || prev_host_ceiling.is_some() {
            self.host_ceiling = None;
        }

        self.recompute(now_ms, true)
    }

    /// Records one completed frame duration and evaluates `750 ms` tumbling hysteresis.
    pub fn record_frame(&mut self, frame_us: u64, now_ms: u64) -> FidelityControlState {
        let dt_ms = self.advance_clock(now_ms);
        let budget_us = self.snapshot.refresh_rate.interval_us().max(1);

        self.histogram.record(frame_us, budget_us);
        let active_dt = if dt_ms > WINDOW_DURATION_MS {
            WINDOW_DURATION_MS
        } else {
            dt_ms
        };
        if frame_us <= budget_us {
            self.clean_active_ms = self.clean_active_ms.saturating_add(active_dt);
            self.clean_active_frames = self.clean_active_frames.saturating_add(1);
        } else {
            self.clean_active_ms = 0;
            self.clean_active_frames = 0;
        }

        let window_elapsed = now_ms.saturating_sub(self.window_start_ms);
        if window_elapsed >= WINDOW_DURATION_MS {
            let window_p95 = self.histogram.p95_upper_us(budget_us);
            if let Some(p95) = window_p95 {
                if !self.ewma_initialized {
                    self.ewma_p95_us = p95;
                    self.ewma_initialized = true;
                } else {
                    self.ewma_p95_us =
                        (self.ewma_p95_us.saturating_mul(3).saturating_add(p95) + 2) / 4;
                }
            }
            self.histogram.clear();
            self.window_start_ms = now_ms;

            if matches!(self.mode, FidelityMode::Auto) && self.ewma_initialized {
                let current_over = window_p95.is_some_and(|p95| p95 > budget_us);
                let over_budget = current_over && self.ewma_p95_us > budget_us;
                if over_budget {
                    self.clean_active_ms = 0;
                    self.clean_active_frames = 0;
                    self.quiescent_wall_ms = 0;
                    if (self.budget_tier as u8) > (self.snapshot.surface_range.min as u8) {
                        self.budget_tier = self.budget_tier.step_down();
                    }
                    self.oscillation_level = self.oscillation_level.saturating_add(1);
                    if self.oscillation_level >= 4 {
                        self.session_latched = true;
                        self.active_cooldown_ms = COOLDOWN_L3_MS;
                    } else {
                        self.active_cooldown_ms = kernel_cooldown_for_level(self.oscillation_level);
                    }
                    return self.recompute(now_ms, true);
                } else if !self.session_latched
                    && self.ewma_p95_us <= budget_us
                    && self.quiescent_wall_ms >= self.active_cooldown_ms
                    && self.clean_active_ms >= STEP_UP_CLEAN_ACTIVE_MS
                    && self.clean_active_frames >= STEP_UP_CLEAN_ACTIVE_FRAMES
                    && (self.budget_tier as u8) < (self.snapshot.surface_range.max as u8)
                {
                    self.budget_tier = self.budget_tier.step_up();
                    self.clean_active_ms = 0;
                    self.clean_active_frames = 0;
                    self.quiescent_wall_ms = 0;
                    return self.recompute(now_ms, false);
                }
            }
        }

        self.recompute(now_ms, false)
    }

    /// Returns the current externally observable [`FidelityControlState`].
    #[must_use]
    pub fn state(&self) -> FidelityControlState {
        let requested = match self.mode {
            FidelityMode::Auto => self.snapshot.surface_range.max,
            FidelityMode::Pinned(tier) => tier,
        };
        let backdrop =
            resolve_kernel_backdrop(self.effective, self.latched_backdrop, &self.snapshot);
        FidelityControlState {
            mode: self.mode,
            requested,
            effective: self.effective,
            clamp_mask: self.clamp_mask,
            latched_backdrop: self.latched_backdrop,
            backdrop,
            oscillation_level: self.oscillation_level,
            session_latched: self.session_latched,
            ewma_p95_us: self.ewma_p95_us,
        }
    }

    /// Returns the resolved [`FidelityEffectIntent`] for the active fidelity tier.
    #[must_use]
    pub fn effect_intent(&self) -> FidelityEffectIntent {
        let backdrop =
            resolve_kernel_backdrop(self.effective, self.latched_backdrop, &self.snapshot);
        let allow_shadows = self.effective.allows_shadows()
            && !self.snapshot.high_contrast
            && !self.snapshot.true_black_oled
            && !self.snapshot.software_fallback;
        let allow_motion = self.effective.allows_motion() && !self.snapshot.reduced_motion;
        let transition_ms = if !allow_motion {
            0
        } else if self.effective == FidelityProfile::Optical {
            250
        } else if self.effective == FidelityProfile::Layered {
            180
        } else {
            120
        };
        let shader_pass = match (self.effective, backdrop) {
            (
                FidelityProfile::Optical,
                EffectiveBackdropPresentation::TranslucentWithScrim { .. },
            ) => FidelityShaderPass::KawaseDown,
            (
                FidelityProfile::Layered,
                EffectiveBackdropPresentation::TranslucentWithScrim { .. },
            ) => FidelityShaderPass::VibrancyComposite,
            (
                FidelityProfile::Balanced,
                EffectiveBackdropPresentation::TranslucentWithScrim { .. },
            ) => FidelityShaderPass::ScrimTint,
            _ => FidelityShaderPass::None,
        };
        FidelityEffectIntent {
            tier: self.effective,
            allow_shadows,
            allow_motion,
            transition_ms,
            backdrop,
            shader_pass,
        }
    }

    /// Returns the startup verdict captured at kernel initialization.
    #[must_use]
    pub const fn startup_verdict(&self) -> FidelityStartupVerdict {
        self.startup_verdict
    }

    /// Returns the current EWMA `p95` frame duration in microseconds.
    #[must_use]
    pub const fn ewma_p95_us(&self) -> u64 {
        self.ewma_p95_us
    }

    /// Returns the retained inline transition history in chronological order.
    #[must_use]
    pub fn transitions(&self) -> Vec<FidelityTransitionRecord> {
        let mut out = Vec::with_capacity(self.transition_len);
        for offset in 0..self.transition_len {
            let idx = (self.transition_head + offset) % TRANSITION_RING_CAP;
            out.push(self.transitions[idx]);
        }
        out
    }

    /// Returns the retained transition count (`0..=10`).
    #[must_use]
    pub const fn transition_len(&self) -> usize {
        self.transition_len
    }
}
