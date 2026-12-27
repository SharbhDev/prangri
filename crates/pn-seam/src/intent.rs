//! Bounded non-reentrant `UiIntent` queue (`G11`).

use core::cell::{Cell, RefCell};
use core::fmt;
use std::collections::VecDeque;

use pn_sbc::{BlitError, PaneId, RiskTier, WorkspaceKind};

/// Maximum queued intents retained before fail-closed backpressure.
pub const MAX_INTENT_QUEUE: usize = 256;

/// Errors returned by `pn-seam` queue, arena, and host operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeamError {
    /// Intent queue already holds [`MAX_INTENT_QUEUE`] entries.
    QueueFull,
    /// Re-entrant call into [`IntentQueue::drain_with`] was rejected.
    ReentrantDrain,
    /// `FrameArena` lacks sufficient bytes for the allocation.
    OutOfMemory,
    /// `AtlasSlab` requires a non-zero capacity.
    AtlasCapacityZero,
    /// Lower-level framebuffer or scene blitter failure.
    Blit(BlitError),
}

impl From<BlitError> for SeamError {
    fn from(err: BlitError) -> Self {
        Self::Blit(err)
    }
}

impl fmt::Display for SeamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull => f.write_str("UiIntent queue is full"),
            Self::ReentrantDrain => f.write_str("re-entrant UiIntent queue drain rejected"),
            Self::OutOfMemory => f.write_str("frame arena out of memory"),
            Self::AtlasCapacityZero => f.write_str("atlas slab capacity must be non-zero"),
            Self::Blit(err) => err.fmt(f),
        }
    }
}

impl core::error::Error for SeamError {}

/// Rich error returned by [`IntentQueue::drain_with`] and [`IntentQueue::drain_with_shared`].
///
/// Preserves the failing intent and queue state so callers decide retry or drop policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrainError {
    pub failed_index: usize,
    pub intent: Option<UiIntent>,
    pub cause: SeamError,
    pub remaining: usize,
}

impl From<DrainError> for SeamError {
    fn from(err: DrainError) -> Self {
        err.cause
    }
}

impl fmt::Display for DrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "intent drain failed at index {} (remaining {}): {}",
            self.failed_index, self.remaining, self.cause
        )
    }
}

impl core::error::Error for DrainError {}

/// Headless semantic user-interface commands routed across `StranglerSeam`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiIntent {
    FocusPane(PaneId),
    InsertChar {
        pane: PaneId,
        col: u32,
        row: u32,
        ch: char,
    },
    ScrollUp {
        pane: PaneId,
        lines: u32,
    },
    MorphWorkspace(WorkspaceKind),
    SetSafetyTier {
        tier: RiskTier,
        cvd_safe: bool,
    },
    SetMorphLevel {
        auto: bool,
        level_pct: u8,
    },
    InvalidatePane(PaneId),
}

struct DrainFlagGuard<'a>(&'a Cell<bool>);

impl Drop for DrainFlagGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

/// Bounded FIFO intent queue that rejects re-entrant drain calls fail-closed.
#[derive(Debug)]
pub struct IntentQueue {
    items: RefCell<VecDeque<UiIntent>>,
    draining: Cell<bool>,
}

impl Clone for IntentQueue {
    fn clone(&self) -> Self {
        Self {
            items: RefCell::new(self.items.borrow().clone()),
            draining: Cell::new(false),
        }
    }
}

impl Default for IntentQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl IntentQueue {
    /// Creates an empty non-reentrant intent queue.
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: RefCell::new(VecDeque::new()),
            draining: Cell::new(false),
        }
    }

    /// Returns the number of queued intents.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.borrow().len()
    }

    /// Reports whether the queue holds zero intents.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.borrow().is_empty()
    }

    /// Reports whether a batch drain is currently executing.
    #[must_use]
    pub fn is_draining(&self) -> bool {
        self.draining.get()
    }

    /// Enqueues one [`UiIntent`], failing closed at [`MAX_INTENT_QUEUE`].
    pub fn push(&mut self, intent: UiIntent) -> Result<(), SeamError> {
        self.push_shared(intent)
    }

    /// Enqueues one [`UiIntent`] via shared reference, failing closed at [`MAX_INTENT_QUEUE`].
    pub fn push_shared(&self, intent: UiIntent) -> Result<(), SeamError> {
        let mut items = self.items.borrow_mut();
        if items.len() >= MAX_INTENT_QUEUE {
            return Err(SeamError::QueueFull);
        }
        items.push_back(intent);
        Ok(())
    }

    /// Drains the current batch iteratively while rejecting re-entrant calls.
    pub fn drain_with<F>(&mut self, f: F) -> Result<usize, DrainError>
    where
        F: FnMut(UiIntent) -> Result<(), SeamError>,
    {
        self.drain_with_shared(f)
    }

    /// Drains the current batch via shared reference so recursive re-entry is rejected at runtime.
    pub fn drain_with_shared<F>(&self, mut f: F) -> Result<usize, DrainError>
    where
        F: FnMut(UiIntent) -> Result<(), SeamError>,
    {
        if self.draining.get() {
            return Err(DrainError {
                failed_index: 0,
                intent: None,
                cause: SeamError::ReentrantDrain,
                remaining: self.items.borrow().len(),
            });
        }
        self.draining.set(true);
        let _guard = DrainFlagGuard(&self.draining);
        let batch_len = self.items.borrow().len();
        let mut applied = 0usize;

        while applied < batch_len {
            let next_intent = self.items.borrow_mut().pop_front();
            let Some(intent) = next_intent else {
                break;
            };
            if let Err(cause) = f(intent) {
                return Err(DrainError {
                    failed_index: applied,
                    intent: Some(intent),
                    cause,
                    remaining: self.items.borrow().len(),
                });
            }
            applied += 1;
        }

        Ok(applied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_with_resets_draining_flag_after_callback_panic() {
        let mut queue = IntentQueue::new();
        assert_eq!(queue.push(UiIntent::FocusPane(PaneId::Editor)), Ok(()));
        assert_eq!(queue.push(UiIntent::FocusPane(PaneId::Terminal)), Ok(()));

        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = queue.drain_with(|_| panic!("simulated callback unwind"));
        }));
        assert!(panicked.is_err());
        assert!(!queue.is_draining());

        let mut drained = Vec::new();
        let res = queue.drain_with(|intent| {
            drained.push(intent);
            Ok(())
        });
        assert_eq!(res, Ok(1));
        assert_eq!(drained, vec![UiIntent::FocusPane(PaneId::Terminal)]);
    }

    #[test]
    fn clone_during_drain_clears_draining_flag() -> Result<(), SeamError> {
        let queue = IntentQueue::new();
        queue.push_shared(UiIntent::FocusPane(PaneId::Editor))?;
        queue.push_shared(UiIntent::FocusPane(PaneId::Terminal))?;

        let mut cloned_snapshot = None;
        let drained = queue.drain_with_shared(|intent| {
            if intent == UiIntent::FocusPane(PaneId::Editor) {
                cloned_snapshot = Some(queue.clone());
            }
            Ok(())
        })?;
        assert_eq!(drained, 2);

        let Some(mut cloned) = cloned_snapshot else {
            return Err(SeamError::QueueFull);
        };
        assert!(!cloned.is_draining());
        assert_eq!(cloned.len(), 1);
        let mut seen = Vec::new();
        let cloned_drained = cloned.drain_with(|intent| {
            seen.push(intent);
            Ok(())
        })?;
        assert_eq!(cloned_drained, 1);
        assert_eq!(seen, vec![UiIntent::FocusPane(PaneId::Terminal)]);
        Ok(())
    }
}
