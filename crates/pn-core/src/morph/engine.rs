//! Deterministic integer adaptive fidelity state machine.

use super::vram::vram_pressure_cap;
use super::{
    BACKOFF_WINDOW_MS, BASE_COOLDOWN_MS, Bps, CRITICAL_AVAILABLE_RAM_BYTES, CRITICAL_PSI_BPS,
    ClampReason, DEFAULT_REFRESH_MHZ, ELEVATED_AVAILABLE_RAM_BYTES, ELEVATED_PSI_BPS,
    EWMA_WEIGHT_BPS, EffectIntent, ExternalPressureEvent, FidelityClampMask, FidelityProfile,
    GpuAdapterKind, HostCapabilitySnapshot, MAX_MORPH_TRANSITION_RECORDS, MAX_MOTION_HORIZON_MS,
    MorphSliderState, MorphTransitionRecord, NON_CRITICAL_RATE_LIMIT_MS, PowerSource, ProbeHealth,
    RemoteKind, SOFT_FADE_MS, STABILITY_STEP_UP_MS, SUSTAINED_MISS_MS, ShaderPassId, THEME_COUNT,
    ThermalLevel, TierRange, TumblingHistogram, WINDOW_MS, YieldSignal, resolve_backdrop_vibrancy,
    target_budget_us, theme_scrim_min_bps, tier_capabilities,
};

/// Deterministic, allocation-free integer adaptive fidelity state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MorphPolicyEngine {
    tier_range: TierRange,
    current_profile: FidelityProfile,
    histogram: TumblingHistogram,
    sample_count: u32,
    window_start_ms: Option<u64>,
    last_sample_ms: Option<u64>,
    last_budget_us: u64,
    ewma_p95_us: u64,
    miss_started_ms: Option<u64>,
    stable_started_ms: Option<u64>,
    demotion_timestamps_ms: [u64; 4],
    demotion_count: u8,
    backoff_step: u8,
    cooldown_until_ms: u64,
    session_latched: bool,
    last_transition_ms: Option<u64>,
    frames_missed_deadline: u32,
    active_yield: Option<YieldSignal>,
    last_clamp_mask: FidelityClampMask,
    pending_transitions: [Option<MorphTransitionRecord>; MAX_MORPH_TRANSITION_RECORDS],
    transition_head: u8,
    transition_len: u8,
}

impl MorphPolicyEngine {
    pub fn new(tier_range: TierRange) -> Self {
        let initial = tier_range.clamp(FidelityProfile::Balanced);
        Self {
            tier_range,
            current_profile: initial,
            histogram: TumblingHistogram::new(),
            sample_count: 0,
            window_start_ms: None,
            last_sample_ms: None,
            last_budget_us: 16_670,
            ewma_p95_us: 0,
            miss_started_ms: None,
            stable_started_ms: None,
            demotion_timestamps_ms: [0u64; 4],
            demotion_count: 0,
            backoff_step: 0,
            cooldown_until_ms: 0,
            session_latched: false,
            last_transition_ms: None,
            frames_missed_deadline: 0,
            active_yield: None,
            last_clamp_mask: FidelityClampMask::NONE,
            pending_transitions: [None; MAX_MORPH_TRANSITION_RECORDS],
            transition_head: 0,
            transition_len: 0,
        }
    }

    pub fn apply_yield_signal(&mut self, signal: YieldSignal) {
        self.active_yield = Some(signal);
    }

    pub fn clear_yield_signal(&mut self) {
        self.active_yield = None;
    }

    pub const fn active_profile(&self) -> FidelityProfile {
        self.current_profile
    }

    pub const fn ewma_p95_us(&self) -> u64 {
        self.ewma_p95_us
    }

    pub const fn is_session_latched(&self) -> bool {
        self.session_latched
    }

    /// Returns the active [`FidelityClampMask`] recorded by the last [`Self::evaluate`].
    #[must_use]
    pub const fn clamp_mask(&self) -> FidelityClampMask {
        self.last_clamp_mask
    }

    /// Returns the static APCA-verified scrim opacity in basis points for `theme_idx`.
    #[must_use]
    pub const fn scrim_alpha_bps(&self, theme_idx: usize) -> u16 {
        if theme_idx >= THEME_COUNT {
            Bps::MAX
        } else {
            theme_scrim_min_bps(theme_idx as u8).value()
        }
    }

    /// Returns the number of buffered transition records (`0..=10`).
    #[must_use]
    pub const fn transition_count(&self) -> usize {
        self.transition_len as usize
    }

    /// Returns the buffered transition record at chronological index `idx` without allocating.
    #[must_use]
    pub fn transition_at(&self, idx: usize) -> Option<&MorphTransitionRecord> {
        if idx >= usize::from(self.transition_len) {
            return None;
        }
        let slot = (usize::from(self.transition_head) + idx) % MAX_MORPH_TRANSITION_RECORDS;
        self.pending_transitions[slot].as_ref()
    }

    pub fn reset_backoff(&mut self) {
        self.session_latched = false;
        self.backoff_step = 0;
        self.cooldown_until_ms = 0;
        self.demotion_timestamps_ms = [0u64; 4];
        self.demotion_count = 0;
        self.miss_started_ms = None;
        self.stable_started_ms = None;
        self.frames_missed_deadline = 0;
        self.active_yield = None;
    }

    pub fn drain_transitions(&mut self) -> Vec<MorphTransitionRecord> {
        let mut out = Vec::with_capacity(usize::from(self.transition_len));
        for idx in 0..usize::from(self.transition_len) {
            let slot = (usize::from(self.transition_head) + idx) % MAX_MORPH_TRANSITION_RECORDS;
            if let Some(rec) = self.pending_transitions[slot].take() {
                out.push(rec);
            }
        }
        self.transition_head = 0;
        self.transition_len = 0;
        out
    }

    /// Records one frame duration in microseconds using the last evaluated frame budget.
    pub fn record_frame_time_us(&mut self, frame_us: u64, now_ms: u64) {
        self.record_frame_time_with_budget_us(frame_us, self.last_budget_us, now_ms);
    }

    /// Records one frame duration in microseconds against an explicit `budget_us` (`O(1)`, zero-alloc).
    pub fn record_frame_time_with_budget_us(&mut self, frame_us: u64, budget_us: u64, now_ms: u64) {
        let safe_budget = budget_us.max(1);
        self.last_budget_us = safe_budget;
        if let Some(prev) = self.last_sample_ms
            && now_ms < prev
        {
            self.histogram.clear();
            self.window_start_ms = Some(now_ms);
            self.last_sample_ms = Some(now_ms);
            self.sample_count = 0;
            return;
        }
        let win_start = *self.window_start_ms.get_or_insert(now_ms);
        if now_ms.saturating_sub(win_start) >= WINDOW_MS {
            self.histogram.clear();
            self.window_start_ms = Some(now_ms);
        }
        self.last_sample_ms = Some(now_ms);
        self.histogram.record(frame_us, safe_budget);
        self.sample_count = self.sample_count.saturating_add(1);
        let p95 = self.histogram.p95_upper_us(safe_budget).unwrap_or(0);
        if self.ewma_p95_us == 0 {
            self.ewma_p95_us = p95;
        } else {
            self.ewma_p95_us =
                (EWMA_WEIGHT_BPS * p95 + (10_000 - EWMA_WEIGHT_BPS) * self.ewma_p95_us) / 10_000;
        }
    }

    const fn cooldown_for_step(step: u8) -> (u64, bool) {
        match step {
            0 => (BASE_COOLDOWN_MS, false),
            1 => (120_000, false),
            2 => (600_000, false),
            _ => (u64::MAX, true),
        }
    }

    fn record_demotion_timestamp(&mut self, now_ms: u64) -> usize {
        let cutoff = now_ms.saturating_sub(BACKOFF_WINDOW_MS);
        let mut kept = [0u64; 4];
        let mut kept_len = 0usize;
        for &ts in self
            .demotion_timestamps_ms
            .iter()
            .take(usize::from(self.demotion_count))
        {
            if ts >= cutoff && kept_len < kept.len() {
                kept[kept_len] = ts;
                kept_len += 1;
            }
        }
        if kept_len < kept.len() {
            kept[kept_len] = now_ms;
            kept_len += 1;
        } else {
            kept.copy_within(1.., 0);
            kept[3] = now_ms;
        }
        self.demotion_timestamps_ms = kept;
        self.demotion_count = kept_len as u8;
        kept_len
    }

    fn push_transition(
        &mut self,
        from: FidelityProfile,
        to: FidelityProfile,
        reason: Option<ClampReason>,
        cooldown_ms: u64,
        snapshot: &HostCapabilitySnapshot,
        now_ms: u64,
    ) {
        if from == to {
            return;
        }
        let eff_mhz = if snapshot.display_refresh_mhz == 0 {
            DEFAULT_REFRESH_MHZ
        } else {
            snapshot.display_refresh_mhz
        };
        let display_hz = (eff_mhz / 1_000).max(1);
        let active_hz = snapshot
            .max_refresh_hz
            .map_or(display_hz, |cap| display_hz.min(cap.max(1)));
        let rec = MorphTransitionRecord {
            from,
            to,
            reason,
            cooldown_ms,
            reported_display_hz: display_hz,
            active_pacing_hz: active_hz,
            p99_frame_us: self
                .histogram
                .p95_upper_us(self.last_budget_us)
                .unwrap_or(self.ewma_p95_us),
            frames_missed_deadline: self.frames_missed_deadline,
            timestamp_ms: now_ms,
        };
        if usize::from(self.transition_len) < MAX_MORPH_TRANSITION_RECORDS {
            let slot = (usize::from(self.transition_head) + usize::from(self.transition_len))
                % MAX_MORPH_TRANSITION_RECORDS;
            self.pending_transitions[slot] = Some(rec);
            self.transition_len = self.transition_len.saturating_add(1);
        } else {
            let slot = usize::from(self.transition_head);
            self.pending_transitions[slot] = Some(rec);
            self.transition_head = ((slot + 1) % MAX_MORPH_TRANSITION_RECORDS) as u8;
        }
        self.last_transition_ms = Some(now_ms);
    }

    /// Evaluates the next [`EffectIntent`] deterministically from host state and pressure events.
    pub fn evaluate(
        &mut self,
        snapshot: &HostCapabilitySnapshot,
        slider: &MorphSliderState,
        pressure: &[ExternalPressureEvent],
        now_ms: u64,
    ) -> EffectIntent {
        let latest_pressure = pressure.iter().max_by_key(|p| p.seq).copied();
        let avail_bytes = latest_pressure
            .map(|p| p.available_bytes)
            .or(snapshot.available_ram_bytes);
        let psi_bps = latest_pressure
            .map(|p| p.psi_some_avg10_bps)
            .unwrap_or(snapshot.psi_some_avg10_bps);
        let llm_active = latest_pressure.is_some_and(|p| p.llm_active);
        let vram_budget = latest_pressure
            .and_then(|p| p.vram_budget_bytes)
            .or(snapshot.vram_budget_bytes);
        let vram_usage = latest_pressure
            .and_then(|p| p.vram_usage_bytes)
            .or(snapshot.vram_usage_bytes);

        let mut ceiling = self.tier_range.max;
        let mut reason: Option<ClampReason> = None;
        let mut immediate = false;
        let mut clamp_mask = FidelityClampMask::NONE;

        let mut apply_cap =
            |cap: FidelityProfile, r: ClampReason, is_imm: bool, flag: FidelityClampMask| {
                let clamped = self.tier_range.clamp(cap);
                clamp_mask.insert(flag);
                if (clamped as u8) < (ceiling as u8)
                    || (clamped == ceiling
                        && reason.is_none()
                        && (clamped as u8) < (self.tier_range.max as u8))
                {
                    ceiling = clamped;
                    reason = Some(r);
                    immediate = immediate || is_imm;
                } else if clamped == ceiling && is_imm && !immediate {
                    reason = Some(r);
                    immediate = true;
                }
            };

        if !matches!(snapshot.health.gpu, ProbeHealth::Live)
            || !matches!(snapshot.health.memory, ProbeHealth::Live)
            || snapshot.gpu_kind == GpuAdapterKind::Unknown
        {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::UnverifiedCompositor,
                false,
                FidelityClampMask::PROBE_UNSUPPORTED,
            );
        }

        if snapshot.gpu_kind == GpuAdapterKind::Software {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::SoftwareRasterizer,
                true,
                FidelityClampMask::SOFTWARE_BACKEND,
            );
        } else if snapshot.gpu_kind == GpuAdapterKind::Virtual {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::RemoteSession,
                false,
                FidelityClampMask::REMOTE_SESSION,
            );
        }

        if matches!(
            snapshot.remote_session,
            RemoteKind::Ssh | RemoteKind::Rdp | RemoteKind::VirtualDisplay
        ) {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::RemoteSession,
                true,
                FidelityClampMask::REMOTE_SESSION,
            );
        }

        if avail_bytes.is_some_and(|b| b < CRITICAL_AVAILABLE_RAM_BYTES)
            || psi_bps >= CRITICAL_PSI_BPS
        {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::MemoryCritical,
                true,
                FidelityClampMask::MEMORY_PRESSURE,
            );
        } else if avail_bytes.is_some_and(|b| b < ELEVATED_AVAILABLE_RAM_BYTES)
            || psi_bps >= ELEVATED_PSI_BPS
        {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::MemoryCritical,
                false,
                FidelityClampMask::MEMORY_PRESSURE,
            );
        }

        if let Some((cap, imm)) = vram_pressure_cap(vram_budget, vram_usage) {
            apply_cap(
                cap,
                ClampReason::VramPressure,
                imm,
                FidelityClampMask::VRAM_PRESSURE,
            );
        }

        if matches!(
            snapshot.thermal_state,
            ThermalLevel::Serious | ThermalLevel::Critical
        ) {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::ThermalSerious,
                true,
                FidelityClampMask::THERMAL_PRESSURE,
            );
        }

        if matches!(
            snapshot.power_source,
            PowerSource::Battery | PowerSource::LowPower
        ) {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::BatterySaver,
                false,
                if snapshot.power_source == PowerSource::LowPower {
                    FidelityClampMask::LOW_POWER_MODE
                } else {
                    FidelityClampMask::BATTERY_POWER
                },
            );
        }

        if llm_active {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::LlmYield,
                false,
                FidelityClampMask::HOST_POLICY,
            );
        }
        if let Some(yield_sig) = self.active_yield {
            apply_cap(
                yield_sig.target_ceiling,
                ClampReason::LlmYield,
                true,
                FidelityClampMask::HOST_POLICY,
            );
        }

        if snapshot.os_reduced_motion {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::ReducedMotion,
                true,
                FidelityClampMask::REDUCED_MOTION,
            );
        }
        if snapshot.os_reduced_transparency {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::ReducedTransparency,
                true,
                FidelityClampMask::REDUCED_TRANSPARENCY,
            );
        }
        if snapshot.high_contrast {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::HighContrast,
                true,
                FidelityClampMask::HIGH_CONTRAST,
            );
        }
        if snapshot.true_black_oled {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::TrueBlackOled,
                true,
                FidelityClampMask::TRUE_BLACK_OLED,
            );
        }
        if let Some(mdm) = snapshot.org_mdm_max_fidelity {
            apply_cap(
                mdm,
                ClampReason::OrgMdmCap,
                true,
                FidelityClampMask::HOST_POLICY,
            );
        }
        if let Some(user_cap) = slider.user_ceiling() {
            apply_cap(
                user_cap,
                ClampReason::UserPin,
                false,
                FidelityClampMask::SURFACE_CEILING,
            );
        }

        let budget_us = target_budget_us(snapshot.display_refresh_mhz);
        self.last_budget_us = budget_us;
        let miss_threshold = (9_000 * budget_us) / 10_000;
        let step_up_threshold = (5_500 * budget_us) / 10_000;
        let has_samples = self.sample_count > 0;

        let prev = self.current_profile;
        let mut next = prev;
        let mut next_reason = reason;
        let mut transition_cooldown_ms = 0;

        if (ceiling as u8) < (prev as u8) {
            let rate_ok = immediate
                || self
                    .last_transition_ms
                    .is_none_or(|t| now_ms.saturating_sub(t) >= NON_CRITICAL_RATE_LIMIT_MS);
            if rate_ok {
                next = ceiling;
                self.stable_started_ms = None;
                self.miss_started_ms = None;
            }
        } else if has_samples && self.ewma_p95_us > miss_threshold {
            self.stable_started_ms = None;
            let start = *self.miss_started_ms.get_or_insert(now_ms);
            let demoted = self.tier_range.clamp(prev.step_down());
            if now_ms.saturating_sub(start) >= SUSTAINED_MISS_MS && demoted != prev {
                next = demoted;
                next_reason = Some(ClampReason::FrameDeadlineMiss);
                clamp_mask.insert(FidelityClampMask::FRAME_BUDGET);
                self.frames_missed_deadline = self.frames_missed_deadline.saturating_add(1);
                self.miss_started_ms = None;

                if self.record_demotion_timestamp(now_ms) >= 2 {
                    self.backoff_step = self.backoff_step.saturating_add(1);
                    self.demotion_timestamps_ms = [0u64; 4];
                    self.demotion_count = 0;
                }
                let (cd, latched) = Self::cooldown_for_step(self.backoff_step);
                self.session_latched = latched;
                self.cooldown_until_ms = if latched {
                    u64::MAX
                } else {
                    now_ms.saturating_add(cd)
                };
                transition_cooldown_ms = cd;
            }
        } else {
            self.miss_started_ms = None;
            let eligible_target = ceiling;
            let power_ok_for_layered = snapshot.power_source == PowerSource::Ac
                || (eligible_target as u8) < (FidelityProfile::Layered as u8);
            let env_ok = !llm_active
                && snapshot.thermal_state == ThermalLevel::Nominal
                && !avail_bytes.is_some_and(|b| b < ELEVATED_AVAILABLE_RAM_BYTES)
                && psi_bps < ELEVATED_PSI_BPS
                && power_ok_for_layered;
            let perf_ok = !has_samples || self.ewma_p95_us < step_up_threshold;

            if (eligible_target as u8) > (prev as u8)
                && !self.session_latched
                && now_ms >= self.cooldown_until_ms
                && env_ok
                && perf_ok
            {
                let start = *self.stable_started_ms.get_or_insert(now_ms);
                if now_ms.saturating_sub(start) >= STABILITY_STEP_UP_MS
                    && self
                        .last_transition_ms
                        .is_none_or(|t| now_ms.saturating_sub(t) >= NON_CRITICAL_RATE_LIMIT_MS)
                {
                    next = self.tier_range.clamp(prev.step_up().min(eligible_target));
                    self.stable_started_ms = None;
                }
            } else {
                self.stable_started_ms = None;
            }
        }

        self.last_clamp_mask = clamp_mask;

        if next != prev {
            self.current_profile = next;
            self.push_transition(
                prev,
                next,
                next_reason,
                transition_cooldown_ms,
                snapshot,
                now_ms,
            );
        }

        let caps = tier_capabilities(self.current_profile);
        let effect_mix_bps = self.current_profile.default_effect_mix_bps();
        let blur_enabled = resolve_backdrop_vibrancy(
            snapshot.backdrop_mode,
            snapshot.display_refresh_mhz,
            snapshot.max_refresh_hz,
            self.current_profile,
            snapshot.supports_verified_backdrop_blur,
        ) && !snapshot.os_reduced_transparency
            && !snapshot.high_contrast
            && !snapshot.true_black_oled;
        let shadow_enabled =
            caps.has_elevation_motion && !snapshot.high_contrast && !snapshot.true_black_oled;
        let motion_horizon_ms = if snapshot.os_reduced_motion || !caps.has_elevation_motion {
            0
        } else {
            match self.current_profile {
                FidelityProfile::Balanced => 150,
                FidelityProfile::Layered => SOFT_FADE_MS.min(MAX_MOTION_HORIZON_MS),
                FidelityProfile::Optical => MAX_MOTION_HORIZON_MS,
                _ => 0,
            }
        };

        EffectIntent {
            profile: self.current_profile,
            effect_mix_bps,
            blur_enabled,
            shadow_enabled,
            motion_horizon_ms,
            shader_pass: ShaderPassId::None,
            color_space: snapshot.display_color_space,
        }
    }
}
