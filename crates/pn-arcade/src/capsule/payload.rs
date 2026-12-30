//! Payload, seam preset, action, and shard types.

use super::*;

/// Six payload classes grounded in `design/arcade.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadKind {
    CleanUtf8,
    ClipboardSpoof,
    ClickjackVeil,
    SignalCycle,
    ContrastDrift,
    IdleTimerViolation,
}

/// Required gate action for each payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Pass,
    Shield,
    Audit,
}

impl PayloadKind {
    pub fn expected_action(self) -> Action {
        use Action as A;
        [A::Pass, A::Shield, A::Shield, A::Audit, A::Audit, A::Shield][self as usize]
    }

    pub fn mesh(self) -> MeshId {
        match self {
            Self::CleanUtf8 => MeshId::HexPrism,
            Self::ClipboardSpoof | Self::SignalCycle | Self::IdleTimerViolation => {
                MeshId::SpikedOctahedron
            }
            Self::ClickjackVeil | Self::ContrastDrift => MeshId::DoubleTorus,
        }
    }

    pub fn points(self) -> i32 {
        [100, 200, 300, 250, 250, 300][self as usize]
    }

    pub fn miss_damage(self) -> i32 {
        [0, 25, 30, 25, 20, 25][self as usize]
    }

    pub fn caption(self) -> &'static str {
        self.caption_for(GameKind::Capsule)
    }

    pub fn caption_for(self, kind: GameKind) -> &'static str {
        kind.spec().captions[self as usize]
    }

    pub fn color(self, cvd: bool, hc: bool) -> [f32; 4] {
        if hc || cvd {
            return match self {
                Self::CleanUtf8 => [0.22, 0.74, 0.97, 1.0],
                Self::ClipboardSpoof | Self::ClickjackVeil | Self::IdleTimerViolation => {
                    [0.97, 0.44, 0.44, 1.0]
                }
                Self::SignalCycle => [0.99, 0.90, 0.54, 1.0],
                Self::ContrastDrift => [0.77, 0.71, 0.99, 1.0],
            };
        }
        match self {
            Self::CleanUtf8 => [0.29, 0.87, 0.50, 1.0],
            Self::ClipboardSpoof | Self::ClickjackVeil | Self::IdleTimerViolation => {
                [0.93, 0.33, 0.49, 1.0]
            }
            Self::SignalCycle => [0.93, 0.61, 0.04, 1.0],
            Self::ContrastDrift => [0.22, 0.74, 0.97, 1.0],
        }
    }
}

/// Verified Wave-4 `StranglerSeam` failover presets mapped to live Rust gate rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeamPreset {
    LockOverlayZ = 0,
    QuarantineClipboard = 1,
    ThrottleIdleZeroHz = 2,
}

impl SeamPreset {
    pub fn from_u8(v: u8) -> Option<Self> {
        let all = [
            Self::LockOverlayZ,
            Self::QuarantineClipboard,
            Self::ThrottleIdleZeroHz,
        ];
        all.get(v as usize).copied()
    }

    pub fn snippet(self) -> &'static str {
        self.snippet_for(GameKind::Capsule)
    }

    pub fn snippet_for(self, kind: GameKind) -> &'static str {
        kind.spec().presets[self as usize]
    }

    pub fn matches(self, kind: PayloadKind) -> bool {
        match self {
            Self::LockOverlayZ => kind == PayloadKind::ClickjackVeil,
            Self::QuarantineClipboard => kind == PayloadKind::ClipboardSpoof,
            Self::ThrottleIdleZeroHz => kind == PayloadKind::IdleTimerViolation,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Payload {
    pub kind: PayloadKind,
    pub lane: u8,
    pub z: f32,
    pub speed: f32,
    pub mutated: bool,
    pub active: bool,
    pub boss_hp: u8,
}

impl Payload {
    pub(super) fn new(kind: PayloadKind, lane: u8, z: f32, speed: f32, boss_hp: u8) -> Self {
        Self {
            kind,
            lane,
            z,
            speed,
            mutated: boss_hp > 0,
            active: true,
            boss_hp,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Shard {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) z: f32,
    pub(super) vx: f32,
    pub(super) vy: f32,
    pub(super) vz: f32,
    pub(super) life: f32,
    pub(super) color: [f32; 4],
}
