//! Prangri 6-title 3-lane, 4-wave procedural 3D WebGL2 arcade engine.

use crate::math::{Mat4, SplitMix64, Vec3, format_utc_day};
use crate::protocol::{
    AudioCue, CmdOp, GAME_ID_CAPSULE, GAME_ID_CONTRAST, GAME_ID_INPUT, GAME_ID_SEAM, GAME_ID_TEXT,
    GAME_ID_TILE, HDR_FLAG_FOCUS, HDR_FLAG_GAME_OVER, HDR_FLAG_PRESET_ACTIVE,
    HDR_FLAG_REDUCED_MOTION, HDR_FLAG_VEIL_ACTIVE, HDR_FLAG_VICTORY, HDR_FLAG_XRAY, IN_AUDIT,
    IN_DISMISS, IN_FOCUS, IN_LEFT, IN_PASS, IN_RIGHT, IN_SHIELD, IN_XRAY, InputState, MeshId,
    OPT_CVD_SAFE, OPT_HIGH_CONTRAST, OPT_REDUCED_MOTION, OPT_RESTART, push_f32,
};

mod draw;
mod payload;
mod titles;

use payload::Shard;
pub use payload::{Action, Payload, PayloadKind, SeamPreset};
pub use titles::{
    GameKind, SPEC_CAPSULE, SPEC_CONTRAST, SPEC_INPUT, SPEC_SEAM, SPEC_TEXT, SPEC_TILE, TitleSpec,
};

const LANE_X: [f32; 3] = [-2.3, 0.0, 2.3];
const GOLD: [f32; 4] = [1.0, 0.88, 0.25, 1.0];
const RED: [f32; 4] = [0.98, 0.24, 0.20, 1.0];
const CYAN: [f32; 4] = [0.22, 0.74, 0.97, 1.0];
const GREEN: [f32; 4] = [0.29, 0.87, 0.50, 1.0];
const SPAWN_Z: f32 = -32.0;
const INTERCEPT_Z: f32 = -2.2;
const BREACH_Z: f32 = 1.6;
const MAX_FLASH_HZ: f32 = 3.0;
const MIN_FLASH_INTERVAL_S: f32 = 1.0 / MAX_FLASH_HZ;

/// Grade lookup matching `design/arcade.md` cutoffs.
pub fn score_grade(score: i32) -> &'static str {
    score_grade_for(GameKind::Capsule, score)
}

pub fn score_grade_for(kind: GameKind, score: i32) -> &'static str {
    let idx = [9_500, 7_500, 5_500, 3_500, 1_500]
        .iter()
        .position(|&min| score >= min)
        .unwrap_or(5);
    kind.spec().grades[idx]
}

/// Playable 4-title Prangri WebGL2 arcade state machine.
pub struct CapsuleGame {
    pub kind: GameKind,
    pub utc_day: u32,
    pub wave: u8,
    pub hp: i32,
    pub score: i32,
    pub focus: i32,
    pub streak: u32,
    pub player_lane: u8,
    pub xray: bool,
    pub veil_active: bool,
    pub veil_shown: bool,
    pub preset_open: bool,
    pub active_preset: Option<SeamPreset>,
    pub game_over: bool,
    pub victory: bool,
    pub cvd_safe: bool,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub time_s: f32,
    pub focus_timer: f32,
    pub hitstop_timer: f32,
    pub flash_timer: f32,
    pub flash_cooldown: f32,
    pub ripple: f32,
    pub shield_flash: [f32; 3],
    pub spawn_timer: f32,
    pub wave_cleared_count: u32,
    pub fastest_ms: u32,
    pub perfect_hits: u32,
    pub caption: &'static str,
    rng: SplitMix64,
    pub(crate) shake_timer: f32,
    pub(crate) boss_spawned: bool,
    pub(crate) perfect_timer: f32,
    pub(crate) wave_flash: f32,
    last_hit_lane: u8,
    last_hit_z: f32,
    last_hit_color: [f32; 4],
    cam_x: f32,
    pub(crate) recoil: f32,
    pub(crate) payloads: Vec<Payload>,
    shards: Vec<Shard>,
    last_actions: u8,
}

impl CapsuleGame {
    pub fn new(utc_day: u32, opts: u8) -> Self {
        Self::new_for(GameKind::Capsule, utc_day, opts)
    }

    pub fn new_for(kind: GameKind, utc_day: u32, opts: u8) -> Self {
        let mut rng = SplitMix64::from_daily_seed(kind.id(), utc_day);
        let first = Payload::new(PayloadKind::ClipboardSpoof, 1, -16.0, 3.4, 0);
        let _ = rng.next_u64();
        Self {
            kind,
            utc_day,
            wave: 1,
            hp: 100,
            score: 0,
            focus: 50,
            streak: 0,
            player_lane: 1,
            xray: false,
            veil_active: false,
            veil_shown: false,
            preset_open: false,
            active_preset: None,
            game_over: false,
            victory: false,
            cvd_safe: opts & OPT_CVD_SAFE != 0,
            high_contrast: opts & OPT_HIGH_CONTRAST != 0,
            reduced_motion: opts & OPT_REDUCED_MOTION != 0,
            time_s: 0.0,
            focus_timer: 1.5,
            hitstop_timer: 0.0,
            flash_timer: 0.0,
            flash_cooldown: 0.0,
            ripple: 0.0,
            shield_flash: [0.0; 3],
            spawn_timer: 1.6,
            wave_cleared_count: 0,
            fastest_ms: 999,
            perfect_hits: 0,
            caption: kind.spec().start_caption,
            rng,
            shake_timer: 0.0,
            boss_spawned: false,
            perfect_timer: 0.0,
            wave_flash: 0.0,
            last_hit_lane: 1,
            last_hit_z: INTERCEPT_Z,
            last_hit_color: [0.96, 0.62, 0.04, 1.0],
            cam_x: 0.0,
            recoil: 0.0,
            payloads: vec![first],
            shards: Vec::with_capacity(48),
            last_actions: 0,
        }
    }

    pub fn header_flags(&self) -> u32 {
        [
            (self.xray, HDR_FLAG_XRAY),
            (self.focus_timer > 0.0, HDR_FLAG_FOCUS),
            (self.game_over, HDR_FLAG_GAME_OVER),
            (self.reduced_motion, HDR_FLAG_REDUCED_MOTION),
            (self.veil_active, HDR_FLAG_VEIL_ACTIVE),
            (self.preset_open, HDR_FLAG_PRESET_ACTIVE),
            (self.victory, HDR_FLAG_VICTORY),
        ]
        .into_iter()
        .fold(0, |f, (on, bit)| if on { f | bit } else { f })
    }

    fn trigger_flash(&mut self, amt: f32) {
        if self.reduced_motion || self.flash_cooldown > 0.0 {
            return;
        }
        self.flash_timer = amt.min(0.18);
        self.flash_cooldown = MIN_FLASH_INTERVAL_S;
    }

    fn spawn_shards(&mut self, lane: u8, z: f32, color: [f32; 4]) {
        if self.reduced_motion {
            return;
        }
        let cx = LANE_X[usize::from(lane.min(2))];
        for _ in 0..8 {
            let rx = ((self.rng.next_u32_range(200) as f32) / 100.0) - 1.0;
            let ry = ((self.rng.next_u32_range(160) as f32) / 100.0) + 0.3;
            let rz = ((self.rng.next_u32_range(200) as f32) / 100.0) - 1.0;
            self.shards.push(Shard {
                x: cx,
                y: 0.9,
                z,
                vx: rx * 4.2,
                vy: ry * 3.8,
                vz: rz * 2.5,
                life: 0.55,
                color,
            });
        }
        if self.shards.len() > 48 {
            let extra = self.shards.len() - 48;
            self.shards.drain(0..extra);
        }
    }

    fn target_in_lane(&self, lane: u8) -> Option<usize> {
        self.payloads
            .iter()
            .enumerate()
            .filter(|(_, p)| p.active && p.lane == lane && p.z > INTERCEPT_Z - 14.0)
            .max_by(|(_, a), (_, b)| a.z.total_cmp(&b.z))
            .map(|(i, _)| i)
    }

    fn apply_damage(&mut self, k: PayloadKind, mode: u8, audio: &mut Vec<u8>) {
        let s = self.kind.spec();
        if mode == 2 {
            self.score = (self.score - 100).max(0);
        } else {
            self.hp = (self.hp - k.miss_damage()).max(0);
        }
        self.streak = 0;
        if !self.reduced_motion {
            self.shake_timer = 0.14;
        }
        self.trigger_flash(0.18);
        audio.push(if mode == 0 {
            AudioCue::BreachWarn as u8
        } else {
            AudioCue::PenaltyBuzz as u8
        });
        self.caption = [s.breach_caption, s.wrong_caption, s.penalty_caption][mode as usize];
        if self.hp <= 0 {
            self.finish(false);
        }
    }

    pub fn apply_action(&mut self, action: Action, audio: &mut Vec<u8>) {
        if self.game_over || self.veil_active {
            return;
        }
        let lane = self.player_lane;
        self.shield_flash[usize::from(lane.min(2))] = 1.0;
        let Some(idx) = self.target_in_lane(lane) else {
            return;
        };
        let p = self.payloads[idx];
        let correct = p.kind.expected_action() == action;
        let color = p.kind.color(self.cvd_safe, self.high_contrast);
        if correct {
            self.streak = self.streak.saturating_add(1);
            let mult = self.streak.min(4) as i32;
            let focus_bonus = if self.focus_timer > 0.0 { 50 } else { 0 };
            let perfect = (INTERCEPT_Z - 2.2..=INTERCEPT_Z + 0.6).contains(&p.z);
            let clutch = !perfect && p.z > INTERCEPT_Z + 0.6 && p.kind.miss_damage() > 0;
            let pb = if self.perfect_hits >= 2 { 250 } else { 150 };
            let perf_bonus = if perfect { pb } else { 0 };
            self.score +=
                p.kind.points() * mult + focus_bonus + perf_bonus + if clutch { 100 } else { 0 };
            let fb = if perfect {
                10
            } else if clutch {
                15
            } else {
                0
            };
            self.focus = (self.focus + 25 + fb).min(100);
            if self.streak.is_multiple_of(10) {
                self.score += 300;
                self.focus = 100;
                for sl in 0..3u8 {
                    self.spawn_shards(sl, INTERCEPT_Z - 1.5, GOLD);
                }
            }
            let react_ms = ((BREACH_Z - p.z).max(0.1) * 45.0) as u32;
            self.fastest_ms = self.fastest_ms.min(react_ms.max(80));
            self.caption = p.kind.caption_for(self.kind);
            self.hitstop_timer = 0.04;
            self.ripple = 0.02;
            self.recoil = 1.0;
            (self.last_hit_lane, self.last_hit_z, self.last_hit_color) = (lane, p.z, color);
            if perfect {
                self.perfect_timer = 0.45;
                self.perfect_hits += 1;
                audio.push(AudioCue::PresetApply as u8);
                self.spawn_shards(lane, p.z, [1.0, 0.92, 0.45, 1.0]);
                if self.streak >= 6 {
                    if self.hp < 100 {
                        self.hp = (self.hp + 5).min(100);
                    }
                    for sf in &mut self.shield_flash {
                        *sf = sf.max(0.45);
                    }
                    for (oi, other) in self.payloads.iter_mut().enumerate() {
                        if oi != idx
                            && other.active
                            && other.boss_hp == 0
                            && other.z > SPAWN_Z + 3.0
                        {
                            other.z = (other.z - 1.4).max(SPAWN_Z);
                        }
                    }
                }
            } else if clutch {
                audio.push(AudioCue::PresetApply as u8);
                self.spawn_shards(lane, p.z, [0.85, 0.96, 1.0, 1.0]);
            }
            if p.boss_hp > 1 {
                self.payloads[idx].boss_hp -= 1;
                if self.payloads[idx].boss_hp == 1 {
                    self.payloads[idx].speed *= 1.25;
                    self.ripple = 0.02;
                    if !self.reduced_motion {
                        self.shake_timer = 0.14;
                    }
                    for bl in 0..3u8 {
                        self.spawn_shards(bl, p.z, GOLD);
                    }
                }
                self.payloads[idx].lane = (p.lane + 1) % 3;
                let nl = usize::from((p.lane + 1) % 3);
                self.shield_flash[nl] = self.shield_flash[nl].max(0.85);
                self.payloads[idx].z = (p.z - 6.5).max(SPAWN_Z);
                self.score += 400;
                self.spawn_shards(lane, p.z, color);
                audio.push(AudioCue::ShieldSlam as u8);
            } else if p.boss_hp == 1 {
                self.payloads[idx].active = false;
                self.payloads[idx].boss_hp = 0;
                self.score += 1_000;
                self.wave_cleared_count += 2;
                for bl in 0..3u8 {
                    self.spawn_shards(bl, p.z, color);
                }
                audio.push(AudioCue::WaveClear as u8);
                self.advance_wave_if_ready(audio);
            } else {
                self.payloads[idx].active = false;
                self.wave_cleared_count += 1;
                if self.kind.spec().rewind_on_hit {
                    for other in &mut self.payloads {
                        if other.active && other.z > SPAWN_Z + 4.0 {
                            other.z = (other.z - 2.4).max(SPAWN_Z);
                        }
                    }
                }
                self.spawn_shards(lane, p.z, color);
                audio.push(match action {
                    Action::Shield => AudioCue::ShieldSlam as u8,
                    Action::Pass => AudioCue::PassLock as u8,
                    Action::Audit => AudioCue::AuditStasis as u8,
                });
                self.advance_wave_if_ready(audio);
            }
            self.trigger_flash(0.16);
        } else {
            self.payloads[idx].active = false;
            let mode = if p.kind == PayloadKind::CleanUtf8 {
                2
            } else {
                1
            };
            self.apply_damage(p.kind, mode, audio);
        }
    }

    fn advance_wave_if_ready(&mut self, audio: &mut Vec<u8>) {
        let next = match (self.wave, self.wave_cleared_count) {
            (1, 2..) => Some(2),
            (2, 7..) => Some(3),
            (3, 13..) => Some(4),
            (4, 20..) => {
                self.finish(true);
                audio.push(AudioCue::WaveClear as u8);
                None
            }
            _ => None,
        };
        if let Some(w) = next {
            self.wave = w;
            self.focus = (self.focus + 25).min(100);
            if self.streak >= 4 && self.hp < 100 {
                self.hp = (self.hp + 10).min(100);
            }
            audio.push(AudioCue::WaveClear as u8);
            self.wave_flash = 1.0;
            self.ripple = 0.02;
            for wl in 0..3u8 {
                self.spawn_shards(wl, INTERCEPT_Z - 2.0, GOLD);
            }
            self.trigger_flash(0.14);
            if w == 2 && !self.veil_shown {
                self.veil_shown = true;
                self.veil_active = true;
                self.caption = self.kind.spec().veil_caption;
            } else if w == 4 {
                self.preset_open = true;
                self.caption = self.kind.spec().wave4_caption;
            } else {
                self.caption = self.kind.spec().wave2_caption;
            }
        }
    }

    pub fn apply_preset(&mut self, preset: SeamPreset, audio: &mut Vec<u8>) {
        if self.game_over || self.active_preset.is_some() {
            return;
        }
        self.active_preset = Some(preset);
        self.preset_open = false;
        self.score += 350;
        self.caption = preset.snippet_for(self.kind);
        audio.push(AudioCue::PresetApply as u8);
        let mut cleared = 0u32;
        for p in &mut self.payloads {
            if p.active && p.boss_hp == 0 && preset.matches(p.kind) {
                p.active = false;
                cleared += 1;
            }
        }
        self.wave_cleared_count += cleared;
        self.advance_wave_if_ready(audio);
    }

    fn finish(&mut self, won: bool) {
        self.game_over = true;
        self.victory = won;
        if won {
            self.score += self.hp * 10 + if self.hp == 100 { 500 } else { 0 };
            self.ripple = 0.02;
            for lane in 0..3u8 {
                self.spawn_shards(lane, INTERCEPT_Z - 3.0, GOLD);
            }
            self.caption = self.kind.spec().win_caption;
        } else {
            self.caption = self.kind.spec().lose_caption;
        }
    }

    fn spawn_wave_payload(&mut self) {
        if self.wave == 4 && !self.boss_spawned {
            self.boss_spawned = true;
            let speed = 3.4 * self.kind.spec().speed_mul;
            self.payloads.push(Payload::new(
                PayloadKind::ClickjackVeil,
                1,
                SPAWN_Z,
                speed,
                3,
            ));
            return;
        }
        use PayloadKind as P;
        const K: [P; 6] = [
            P::CleanUtf8,
            P::ClipboardSpoof,
            P::ClickjackVeil,
            P::ContrastDrift,
            P::SignalCycle,
            P::IdleTimerViolation,
        ];
        let lane = self.rng.next_u32_range(3) as u8;
        let roll = self.rng.next_u32_range(6) as usize;
        let kind = K[match self.wave {
            1 => usize::from(!roll.is_multiple_of(3)),
            2 => [0, 1, 2][roll % 3],
            3 => [0, 1, 3, 4, 5, 2][roll],
            _ => [2, 1, 5, 0, 4, 3][roll],
        }];
        let speed = (4.2 + f32::from(self.wave) * 1.15) * self.kind.spec().speed_mul;
        self.payloads
            .push(Payload::new(kind, lane, SPAWN_Z, speed, 0));
        if self.wave >= 2
            && self.payloads.iter().filter(|p| p.active).count() < 4
            && self.rng.next_u32_range(8) < u32::from(self.kind.spec().burst_chance)
        {
            self.payloads
                .push(Payload::new(kind, (lane + 1) % 3, SPAWN_Z - 4.5, speed, 0));
        }
    }

    pub fn tick(&mut self, dt_s: f32, input: InputState, audio: &mut Vec<u8>) {
        let dt_s = if dt_s.is_finite() && dt_s > 0.0 {
            dt_s
        } else {
            0.0
        };
        self.cvd_safe = input.options & OPT_CVD_SAFE != 0;
        self.high_contrast = input.options & OPT_HIGH_CONTRAST != 0;
        self.reduced_motion = input.options & OPT_REDUCED_MOTION != 0;
        if input.options & OPT_RESTART != 0 {
            *self = Self::new_for(self.kind, self.utc_day, input.options);
            return;
        }
        let rising = input.actions & !self.last_actions;
        self.last_actions = input.actions;
        if rising & IN_XRAY != 0 {
            if self.veil_active {
                self.veil_active = false;
                self.caption = self.kind.spec().veil_clear_caption;
            } else {
                self.xray = !self.xray;
            }
        }
        if rising & IN_DISMISS != 0 {
            self.veil_active = false;
            self.xray = false;
        }
        if let Some(p) = SeamPreset::from_u8(input.preset_choice) {
            self.apply_preset(p, audio);
        }
        if input.lane_click <= 2 {
            self.player_lane = input.lane_click;
        }
        if rising & IN_LEFT != 0 {
            self.player_lane = self.player_lane.saturating_sub(1);
        }
        if rising & IN_RIGHT != 0 {
            self.player_lane = (self.player_lane + 1).min(2);
        }
        if rising & IN_FOCUS != 0 && self.focus >= 50 && self.focus_timer <= 0.0 && !self.game_over
        {
            self.focus -= 50;
            self.focus_timer = 2.5;
            self.ripple = 0.02;
            self.shield_flash[usize::from(self.player_lane.min(2))] = 1.0;
            for p in &mut self.payloads {
                if p.active && p.boss_hp == 0 && p.lane == self.player_lane && p.z > SPAWN_Z + 2.0 {
                    p.z = (p.z - 1.5).max(SPAWN_Z);
                }
            }
            audio.push(AudioCue::FocusEnter as u8);
        }
        if rising & IN_SHIELD != 0 {
            self.apply_action(Action::Shield, audio);
        } else if rising & IN_PASS != 0 {
            self.apply_action(Action::Pass, audio);
        } else if rising & IN_AUDIT != 0 {
            self.apply_action(Action::Audit, audio);
        }

        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - dt_s).max(0.0);
            return;
        }
        let target_cx = LANE_X[usize::from(self.player_lane.min(2))] * 0.30;
        self.cam_x += (target_cx - self.cam_x) * (dt_s * 12.0).min(1.0);
        self.shake_timer = (self.shake_timer - dt_s).max(0.0);
        self.perfect_timer = (self.perfect_timer - dt_s).max(0.0);
        self.wave_flash = (self.wave_flash - dt_s * 1.6).max(0.0);
        self.recoil = (self.recoil - dt_s * 6.0).max(0.0);
        self.flash_timer = (self.flash_timer - dt_s).max(0.0);
        self.flash_cooldown = (self.flash_cooldown - dt_s).max(0.0);
        if self.ripple > 0.0 {
            let nr = self.ripple + dt_s * 1.9;
            self.ripple = if nr >= 1.0 { 0.0 } else { nr };
        }
        for sf in &mut self.shield_flash {
            *sf = (*sf - dt_s * 3.0).max(0.0);
        }
        let scale = if self.focus_timer > 0.0 {
            self.focus_timer = (self.focus_timer - dt_s).max(0.0);
            0.35
        } else {
            1.0
        };
        let eff_dt = dt_s * scale;
        self.time_s += eff_dt;
        for sh in &mut self.shards {
            sh.x += sh.vx * eff_dt;
            sh.y += sh.vy * eff_dt;
            sh.z += sh.vz * eff_dt;
            sh.vy -= 9.5 * eff_dt;
            sh.life -= dt_s;
        }
        self.shards.retain(|s| s.life > 0.0);
        if self.game_over || self.xray || self.veil_active {
            return;
        }

        self.spawn_timer -= eff_dt;
        if self.spawn_timer <= 0.0 && self.payloads.iter().filter(|p| p.active).count() < 5 {
            self.spawn_wave_payload();
            self.spawn_timer = (2.2 - f32::from(self.wave) * 0.3).max(0.85);
        }

        let preset = self.active_preset;
        for i in 0..self.payloads.len() {
            if !self.payloads[i].active {
                continue;
            }
            self.payloads[i].z += self.payloads[i].speed * eff_dt;
            if self.payloads[i].kind == PayloadKind::ClickjackVeil
                && !self.payloads[i].mutated
                && self.payloads[i].z > -15.0
            {
                self.payloads[i].mutated = true;
                self.caption = self.kind.spec().mutate_caption;
            }
            if let Some(pr) = preset
                && self.payloads[i].boss_hp == 0
                && pr.matches(self.payloads[i].kind)
                && self.payloads[i].z > INTERCEPT_Z - 4.0
            {
                let p = self.payloads[i];
                let col = p.kind.color(self.cvd_safe, self.high_contrast);
                self.payloads[i].active = false;
                self.score += p.kind.points();
                self.wave_cleared_count += 1;
                self.spawn_shards(p.lane, p.z, col);
                self.shield_flash[usize::from(p.lane.min(2))] = 0.85;
                self.recoil = 0.7;
                self.ripple = 0.02;
                (self.last_hit_lane, self.last_hit_z, self.last_hit_color) = (p.lane, p.z, col);
                audio.push(AudioCue::ShieldSlam as u8);
                continue;
            }
            if self.payloads[i].z >= BREACH_Z {
                let kind = self.payloads[i].kind;
                self.payloads[i].active = false;
                if kind == PayloadKind::CleanUtf8 {
                    self.score += 50;
                } else {
                    self.apply_damage(kind, 0, audio);
                }
            }
        }
        self.payloads.retain(|p| p.active);
        self.advance_wave_if_ready(audio);
    }

    pub fn hud_json(&self) -> String {
        let date = format_utc_day(self.utc_day);
        let spec = self.kind.spec();
        let grade = score_grade_for(self.kind, self.score);
        let rule = self
            .active_preset
            .map(|p| p.snippet_for(self.kind))
            .unwrap_or(spec.default_rule);
        let summary = format!(
            "PRANGRI {} {date} | {grade} | Score {} | Streak {} | Perfect {} | Fastest {} ms | {}",
            spec.tag, self.score, self.streak, self.perfect_hits, self.fastest_ms, spec.url
        );
        let boss_hp = self
            .payloads
            .iter()
            .fold(0u8, |m, p| if p.active { m.max(p.boss_hp) } else { m });
        let focus_on = self.focus_timer > 0.0;
        let overdrive = self.streak >= 6;
        let perfect = self.perfect_timer > 0.0;
        let mult = self.streak.clamp(1, 4);
        let (w, hp, sc, fc) = (self.wave, self.hp, self.score, self.focus);
        let (st, ph, vl) = (self.streak, self.perfect_hits, self.veil_active);
        let (pr, xr, ov) = (self.preset_open, self.xray, self.game_over);
        let (wn, cp) = (self.victory, self.caption);
        let grade = escape_json_str(grade);
        let cp = escape_json_str(cp);
        let rule = escape_json_str(rule);
        let summary = escape_json_str(&summary);
        format!(
            "{{\"wave\":{w},\"hp\":{hp},\"score\":{sc},\"focus\":{fc},\"streak\":{st},\"grade\":\"{grade}\",\"veil\":{vl},\"preset\":{pr},\"xray\":{xr},\"focus_on\":{focus_on},\"overdrive\":{overdrive},\"boss_hp\":{boss_hp},\"perfect\":{perfect},\"mult\":{mult},\"perf_hits\":{ph},\"over\":{ov},\"won\":{wn},\"caption\":\"{cp}\",\"rule_pg\":\"{rule}\",\"summary\":\"{summary}\"}}"
        )
    }
}

fn escape_json_str(raw: &str) -> String {
    const MAX_JSON_ESC_PREALLOC_BYTES: usize = 4_096;
    let mut out = String::with_capacity(raw.len().min(MAX_JSON_ESC_PREALLOC_BYTES));
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0C' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                let _ = core::fmt::Write::write_fmt(&mut out, format_args!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_preset_is_one_shot_and_blocked_after_game_over() {
        let mut g = CapsuleGame::new(20_809, 0);
        let mut aud = Vec::new();
        g.apply_preset(SeamPreset::LockOverlayZ, &mut aud);
        let after_first = g.score;
        assert_eq!(after_first, 350);
        g.apply_preset(SeamPreset::QuarantineClipboard, &mut aud);
        assert_eq!(g.score, after_first);
        assert_eq!(g.active_preset, Some(SeamPreset::LockOverlayZ));

        let mut ended = CapsuleGame::new(20_809, 0);
        ended.game_over = true;
        ended.apply_preset(SeamPreset::LockOverlayZ, &mut aud);
        assert_eq!(ended.score, 0);
        assert_eq!(ended.active_preset, None);
    }

    #[test]
    fn tick_and_draw_sanitize_nonfinite_or_nonpositive_inputs() {
        let mut g = CapsuleGame::new(20_809, 0);
        let mut aud = Vec::new();
        let idle = InputState::default();
        for bad_dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0] {
            g.tick(bad_dt, idle, &mut aud);
        }
        assert!(g.time_s.is_finite() && g.time_s >= 0.0);
        assert!(g.cam_x.is_finite());
        assert!(g.payloads.iter().all(|p| p.z.is_finite()));

        for bad_aspect in [0.0, -1.5, f32::NAN, f32::INFINITY] {
            let mut out = Vec::new();
            let draws = g.emit_draw_commands(&mut out, bad_aspect);
            assert!(draws > 0);
            assert!(out.len() > 16);
        }
    }
}
