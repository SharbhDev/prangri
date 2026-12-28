//! Allocation-free `FfiFaultRing` (`2_048 B`, `Target`) with sticky first-fault
//! retention and per-leaf fail-closed circuit breakers (`ADR-0015`, `K-INV-12`).

#![forbid(unsafe_code)]

use core::mem::{offset_of, size_of};

/// Fixed slot count inside [`FfiFaultRing`].
pub const MAX_FFI_FAULT_SLOTS: usize = 64;

/// Fixed leaf circuit-breaker count inside [`FfiFaultRing`].
pub const MAX_FFI_LEAVES: usize = 8;

/// Faults within [`BREAKER_WINDOW_MS`] required to trip a leaf breaker open.
pub const BREAKER_TRIP_COUNT: u32 = 3;

/// Sliding window in milliseconds used for leaf circuit-breaker trips.
pub const BREAKER_WINDOW_MS: u64 = 5_000;

/// Canonical leaf IDs matching `PN_MAX_FFI_LEAVES`.
pub const LEAF_PRESENT: u32 = 0;
pub const LEAF_WAKE: u32 = 1;
pub const LEAF_IME: u32 = 2;
pub const LEAF_A11Y: u32 = 3;
pub const LEAF_GLYPH: u32 = 4;
pub const LEAF_CLIPBOARD: u32 = 5;
pub const LEAF_MOBILE_SURFACE: u32 = 6;
pub const LEAF_TV_SURFACE: u32 = 7;

/// Numeric fault categories stored in [`FfiFaultEntry`] (`K-INV-12`: zero raw strings).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfiFaultKind {
    None = 0,
    NullPointer = 1,
    AbiMismatch = 2,
    BufferTooSmall = 3,
    CallbackPanic = 4,
    HostError = 5,
    InvalidUtf8 = 6,
    Timeout = 7,
}

/// Fixed 32-byte `#[repr(C)]` fault entry mirroring `pn_FfiFaultEntry_t`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FfiFaultEntry {
    pub timestamp_ms: u64,
    pub seq: u64,
    pub leaf_id: u32,
    pub status_code: u32,
    pub extra: u32,
    pub kind: u8,
    pub tripped: u8,
    pub reserved: u16,
}

impl FfiFaultEntry {
    /// Zero-initialized empty fault slot.
    pub const EMPTY: Self = Self {
        timestamp_ms: 0,
        seq: 0,
        leaf_id: 0,
        status_code: 0,
        extra: 0,
        kind: FfiFaultKind::None as u8,
        tripped: 0,
        reserved: 0,
    };
}

const _: () = {
    assert!(size_of::<FfiFaultEntry>() == 32);
    assert!(size_of::<[FfiFaultEntry; MAX_FFI_FAULT_SLOTS]>() == 2_048);
    assert!(offset_of!(FfiFaultEntry, timestamp_ms) == 0);
    assert!(offset_of!(FfiFaultEntry, seq) == 8);
    assert!(offset_of!(FfiFaultEntry, leaf_id) == 16);
    assert!(offset_of!(FfiFaultEntry, status_code) == 20);
    assert!(offset_of!(FfiFaultEntry, extra) == 24);
    assert!(offset_of!(FfiFaultEntry, kind) == 28);
    assert!(offset_of!(FfiFaultEntry, tripped) == 29);
    assert!(offset_of!(FfiFaultEntry, reserved) == 30);
};

/// Fail-closed state of one per-leaf circuit breaker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakerState {
    Closed,
    Open,
}

/// Per-leaf sliding-window fault tracker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeafBreaker {
    pub window_start_ms: u64,
    pub count: u32,
    pub state: BreakerState,
}

impl LeafBreaker {
    /// Closed zero-count breaker.
    pub const CLOSED: Self = Self {
        window_start_ms: 0,
        count: 0,
        state: BreakerState::Closed,
    };
}

/// Allocation-free `2_048 B` circular fault ring with sticky `first_fault` and `8` breakers.
#[derive(Clone, Debug)]
pub struct FfiFaultRing {
    slots: [FfiFaultEntry; MAX_FFI_FAULT_SLOTS],
    head: usize,
    filled: usize,
    first_fault: Option<FfiFaultEntry>,
    total_faults: u64,
    next_seq: u64,
    breakers: [LeafBreaker; MAX_FFI_LEAVES],
}

impl Default for FfiFaultRing {
    fn default() -> Self {
        Self::new()
    }
}

impl FfiFaultRing {
    /// Creates an empty fault ring with all leaf circuit breakers closed.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [FfiFaultEntry::EMPTY; MAX_FFI_FAULT_SLOTS],
            head: 0,
            filled: 0,
            first_fault: None,
            total_faults: 0,
            next_seq: 1,
            breakers: [LeafBreaker::CLOSED; MAX_FFI_LEAVES],
        }
    }

    /// Returns the fixed byte size of the ring slot array (`2_048 B`).
    #[must_use]
    pub const fn ring_byte_size() -> usize {
        size_of::<[FfiFaultEntry; MAX_FFI_FAULT_SLOTS]>()
    }

    /// Records a numeric fault event, updates the leaf circuit breaker, and returns whether the
    /// breaker is now open (`true` for out-of-range `leaf_id` as a fail-closed guard).
    pub fn record(
        &mut self,
        leaf_id: u32,
        kind: FfiFaultKind,
        status_code: u32,
        extra: u32,
        now_ms: u64,
    ) -> bool {
        let tripped = self.update_breaker(leaf_id, now_ms);
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let entry = FfiFaultEntry {
            timestamp_ms: now_ms,
            seq,
            leaf_id,
            status_code,
            extra,
            kind: kind as u8,
            tripped: u8::from(tripped),
            reserved: 0,
        };
        if self.first_fault.is_none() {
            self.first_fault = Some(entry);
        }
        self.slots[self.head] = entry;
        self.head = (self.head + 1) % MAX_FFI_FAULT_SLOTS;
        if self.filled < MAX_FFI_FAULT_SLOTS {
            self.filled += 1;
        }
        self.total_faults = self.total_faults.saturating_add(1);
        tripped
    }

    /// Clears transient failure count for a `Closed` leaf breaker after a healthy call.
    /// Does not close an `Open` breaker (explicit [`Self::reset_breaker`] is required).
    pub fn record_success(&mut self, leaf_id: u32) {
        let Some(idx) = usize::try_from(leaf_id).ok() else {
            return;
        };
        let Some(breaker) = self.breakers.get_mut(idx) else {
            return;
        };
        if breaker.state == BreakerState::Closed {
            breaker.window_start_ms = 0;
            breaker.count = 0;
        }
    }

    /// Reports whether `leaf_id`'s breaker is open. Out-of-range IDs fail closed (`true`).
    #[must_use]
    pub fn is_breaker_open(&self, leaf_id: u32) -> bool {
        let Some(idx) = usize::try_from(leaf_id).ok() else {
            return true;
        };
        match self.breakers.get(idx) {
            Some(breaker) => breaker.state == BreakerState::Open,
            None => true,
        }
    }

    /// Returns the sticky first fault recorded since creation or [`Self::reset`].
    #[must_use]
    pub const fn first_fault(&self) -> Option<FfiFaultEntry> {
        self.first_fault
    }

    /// Returns saturating total faults recorded since creation or [`Self::reset`].
    #[must_use]
    pub const fn total_faults(&self) -> u64 {
        self.total_faults
    }

    /// Returns the number of populated ring entries (`0..=64`).
    #[must_use]
    pub const fn ring_len(&self) -> usize {
        self.filled
    }

    /// Returns the entry at chronological offset `index` (`0` = oldest retained slot).
    #[must_use]
    pub fn entry_at(&self, index: usize) -> Option<FfiFaultEntry> {
        if index >= self.filled {
            return None;
        }
        let start = if self.filled < MAX_FFI_FAULT_SLOTS {
            0
        } else {
            self.head
        };
        let slot_idx = (start + index) % MAX_FFI_FAULT_SLOTS;
        Some(self.slots[slot_idx])
    }

    /// Explicitly closes a single leaf circuit breaker after operator/host recovery.
    pub fn reset_breaker(&mut self, leaf_id: u32) {
        let Some(idx) = usize::try_from(leaf_id).ok() else {
            return;
        };
        if let Some(breaker) = self.breakers.get_mut(idx) {
            *breaker = LeafBreaker::CLOSED;
        }
    }

    /// Clears all ring slots, sticky first fault, counters, and leaf circuit breakers.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn update_breaker(&mut self, leaf_id: u32, now_ms: u64) -> bool {
        let Some(idx) = usize::try_from(leaf_id).ok() else {
            return true;
        };
        let Some(breaker) = self.breakers.get_mut(idx) else {
            return true;
        };
        if breaker.state == BreakerState::Open {
            return true;
        }
        let window_expired = breaker.count == 0
            || now_ms < breaker.window_start_ms
            || now_ms.saturating_sub(breaker.window_start_ms) > BREAKER_WINDOW_MS;
        if window_expired {
            breaker.window_start_ms = now_ms;
            breaker.count = 1;
        } else {
            breaker.count = breaker.count.saturating_add(1);
        }
        if breaker.count >= BREAKER_TRIP_COUNT {
            breaker.state = BreakerState::Open;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_fault_sticky_across_overflow() {
        let mut ring = FfiFaultRing::new();
        assert_eq!(FfiFaultRing::ring_byte_size(), 2_048);
        assert_eq!(ring.first_fault(), None);

        ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 42, 7, 100);
        for i in 1..=(MAX_FFI_FAULT_SLOTS as u64 + 10) {
            ring.record(
                LEAF_PRESENT,
                FfiFaultKind::Timeout,
                i as u32,
                0,
                100 + i * 10_000,
            );
        }

        assert_eq!(ring.ring_len(), MAX_FFI_FAULT_SLOTS);
        assert_eq!(ring.total_faults(), MAX_FFI_FAULT_SLOTS as u64 + 11);

        let Some(first) = ring.first_fault() else {
            panic!("first_fault must remain latched after ring wrap");
        };
        assert_eq!(first.seq, 1);
        assert_eq!(first.leaf_id, LEAF_GLYPH);
        assert_eq!(first.status_code, 42);
        assert_eq!(first.extra, 7);
        assert_eq!(first.kind, FfiFaultKind::HostError as u8);

        let Some(oldest_retained) = ring.entry_at(0) else {
            panic!("oldest retained slot missing");
        };
        assert_eq!(oldest_retained.seq, 12);
    }

    #[test]
    fn breaker_trips_at_3_faults_in_5s_and_falls_back() {
        let mut ring = FfiFaultRing::new();
        assert!(!ring.is_breaker_open(LEAF_GLYPH));

        // Faults spread past the 5s window do not trip the breaker.
        assert!(!ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 1, 0, 1_000));
        assert!(!ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 2, 0, 2_000));
        ring.record_success(LEAF_GLYPH);
        assert!(!ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 3, 0, 3_000));
        assert!(!ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 4, 0, 9_000));
        assert!(!ring.is_breaker_open(LEAF_GLYPH));

        // Three faults inside 5_000 ms trip Open and latch until explicit reset.
        assert!(!ring.record(LEAF_GLYPH, FfiFaultKind::CallbackPanic, 5, 0, 15_000));
        assert!(!ring.record(LEAF_GLYPH, FfiFaultKind::CallbackPanic, 6, 0, 17_000));
        assert!(ring.record(LEAF_GLYPH, FfiFaultKind::CallbackPanic, 7, 0, 20_000));
        assert!(ring.is_breaker_open(LEAF_GLYPH));

        ring.record_success(LEAF_GLYPH);
        assert!(ring.is_breaker_open(LEAF_GLYPH));

        ring.reset_breaker(LEAF_GLYPH);
        assert!(!ring.is_breaker_open(LEAF_GLYPH));
    }

    #[test]
    fn clock_regression_resets_window_and_oob_leaf_fails_closed() {
        let mut ring = FfiFaultRing::new();
        assert!(!ring.record(LEAF_IME, FfiFaultKind::HostError, 1, 0, 5_000));
        assert!(!ring.record(LEAF_IME, FfiFaultKind::HostError, 2, 0, 6_000));
        // Regressed timestamp re-anchors window at 1 instead of tripping immediately.
        assert!(!ring.record(LEAF_IME, FfiFaultKind::HostError, 3, 0, 1_000));
        assert!(!ring.is_breaker_open(LEAF_IME));

        assert!(ring.is_breaker_open(MAX_FFI_LEAVES as u32));
        assert!(ring.record(MAX_FFI_LEAVES as u32, FfiFaultKind::HostError, 9, 0, 2_000));
    }
}
