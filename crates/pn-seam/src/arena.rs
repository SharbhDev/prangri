//! Bounded retained-mode arenas: `FrameArena`, `PaneEpochArena`, and LRU `AtlasSlab`.

use std::collections::VecDeque;

use pn_sbc::{GLYPH_HEIGHT, PaneId, WorkspaceKind, glyph_8x16};

use crate::intent::SeamError;

/// Hard upper bound on [`FrameArena`] scratch buffer capacity (`16 MiB`).
pub const MAX_FRAME_ARENA_BYTES: usize = 16 * 1024 * 1024;

/// Hard upper bound on live observers retained by [`PaneEpochArena`].
pub const MAX_PANE_OBSERVERS: usize = 4_096;

/// Hard upper bound on cached glyphs inside one [`AtlasSlab`].
pub const MAX_ATLAS_SLAB_CAPACITY: usize = 65_536;

/// Per-frame scratch arena reset to cursor `0` at the end of every frame.
#[derive(Clone, Debug)]
pub struct FrameArena {
    buf: Vec<u8>,
    cursor: usize,
}

impl FrameArena {
    /// Allocates a fixed-capacity per-frame scratch buffer, clamped to [`MAX_FRAME_ARENA_BYTES`].
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let capped = capacity.min(MAX_FRAME_ARENA_BYTES);
        Self {
            buf: vec![0u8; capped],
            cursor: 0,
        }
    }

    /// Allocates a fixed-capacity per-frame scratch buffer, failing closed above [`MAX_FRAME_ARENA_BYTES`].
    pub fn try_new(capacity: usize) -> Result<Self, SeamError> {
        if capacity > MAX_FRAME_ARENA_BYTES {
            return Err(SeamError::OutOfMemory);
        }
        Ok(Self {
            buf: vec![0u8; capacity],
            cursor: 0,
        })
    }

    /// Returns the total byte capacity.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Returns bytes consumed since creation or the last reset.
    #[must_use]
    pub const fn used(&self) -> usize {
        self.cursor
    }

    /// Resets the allocation cursor to `0`.
    pub const fn reset(&mut self) {
        self.cursor = 0;
    }

    /// Copies `data` into the arena scratch buffer, failing closed when full.
    pub fn alloc_bytes(&mut self, data: &[u8]) -> Result<&[u8], SeamError> {
        let end = self
            .cursor
            .checked_add(data.len())
            .ok_or(SeamError::OutOfMemory)?;
        if end > self.buf.len() {
            return Err(SeamError::OutOfMemory);
        }
        let start = self.cursor;
        self.buf[start..end].copy_from_slice(data);
        self.cursor = end;
        Ok(&self.buf[start..end])
    }
}

/// Epoch-stamped observer handle bound to one pane inside [`PaneEpochArena`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObserverHandle {
    pub id: u64,
    pub pane: PaneId,
    pub epoch: u64,
}

/// Swap-reclaimed observer arena preventing leaks across pane invalidations and morphs (`VER-SURF-26`).
#[derive(Clone, Debug)]
pub struct PaneEpochArena {
    pane_epochs: [u64; 4],
    workspace: WorkspaceKind,
    next_id: u64,
    observers: VecDeque<ObserverHandle>,
    total_reclaimed: u64,
}

impl PaneEpochArena {
    /// Creates a new epoch arena with all pane epochs starting at `1`.
    #[must_use]
    pub fn new(workspace: WorkspaceKind) -> Self {
        Self {
            pane_epochs: [1u64; 4],
            workspace,
            next_id: 1,
            observers: VecDeque::new(),
            total_reclaimed: 0,
        }
    }

    /// Returns the active workspace mode.
    #[must_use]
    pub const fn workspace(&self) -> WorkspaceKind {
        self.workspace
    }

    /// Returns the current epoch counter for `pane`.
    #[must_use]
    pub const fn pane_epoch(&self, pane: PaneId) -> u64 {
        self.pane_epochs[pane as usize]
    }

    /// Returns the count of currently live observers.
    #[must_use]
    pub fn active_observer_count(&self) -> usize {
        self.observers.len()
    }

    /// Returns cumulative observers swap-reclaimed since creation.
    #[must_use]
    pub const fn total_reclaimed(&self) -> u64 {
        self.total_reclaimed
    }

    /// Registers a new observer stamped with `pane`'s current epoch, evicting the oldest at [`MAX_PANE_OBSERVERS`].
    pub fn register_observer(&mut self, pane: PaneId) -> ObserverHandle {
        if self.observers.len() >= MAX_PANE_OBSERVERS {
            let _ = self.observers.pop_front();
            self.total_reclaimed = self.total_reclaimed.saturating_add(1);
        }
        while self.observers.iter().any(|obs| obs.id == self.next_id) {
            let next = self.next_id.wrapping_add(1);
            self.next_id = if next == 0 { 1 } else { next };
        }
        let handle = ObserverHandle {
            id: self.next_id,
            pane,
            epoch: self.pane_epochs[pane as usize],
        };
        let next = self.next_id.wrapping_add(1);
        self.next_id = if next == 0 { 1 } else { next };
        self.observers.push_back(handle);
        handle
    }

    /// Registers a new observer, failing closed when [`MAX_PANE_OBSERVERS`] live observers exist.
    pub fn try_register_observer(&mut self, pane: PaneId) -> Result<ObserverHandle, SeamError> {
        if self.observers.len() >= MAX_PANE_OBSERVERS {
            return Err(SeamError::OutOfMemory);
        }
        Ok(self.register_observer(pane))
    }

    /// Reports whether `handle` matches the current pane epoch and remains registered.
    #[must_use]
    pub fn is_live(&self, handle: ObserverHandle) -> bool {
        handle.epoch == self.pane_epochs[handle.pane as usize] && self.observers.contains(&handle)
    }

    /// Advances `pane`'s epoch and swap-reclaims all observers bound to `pane`.
    pub fn invalidate_pane(&mut self, pane: PaneId) -> usize {
        let idx = pane as usize;
        let next_epoch = self.pane_epochs[idx].wrapping_add(1);
        self.pane_epochs[idx] = if next_epoch == 0 { 1 } else { next_epoch };
        let before = self.observers.len();
        self.observers.retain(|obs| obs.pane != pane);
        let reclaimed = before.saturating_sub(self.observers.len());
        self.total_reclaimed = self.total_reclaimed.saturating_add(reclaimed as u64);
        reclaimed
    }

    /// Transitions workspace mode and swap-reclaims all observers cleanly with zero leaks.
    pub fn morph_workspace(&mut self, next: WorkspaceKind) -> usize {
        self.workspace = next;
        let mut reclaimed = 0usize;
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            reclaimed = reclaimed.saturating_add(self.invalidate_pane(pane));
        }
        reclaimed
    }
}

/// Runtime hit/miss/eviction statistics for [`AtlasSlab`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasStats {
    pub len: usize,
    pub capacity: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

#[derive(Clone, Copy, Debug)]
struct AtlasEntry {
    key: (char, u16),
    bitmap: [u8; GLYPH_HEIGHT],
    last_used_tick: u64,
}

/// Fixed-capacity LRU monochrome glyph cache (`W4` bounded memory).
#[derive(Clone, Debug)]
pub struct AtlasSlab {
    cap: usize,
    entries: Vec<AtlasEntry>,
    tick: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl AtlasSlab {
    /// Creates an empty LRU glyph cache holding at most `capacity` entries (`1..=MAX_ATLAS_SLAB_CAPACITY`).
    pub fn new(capacity: usize) -> Result<Self, SeamError> {
        if capacity == 0 {
            return Err(SeamError::AtlasCapacityZero);
        }
        if capacity > MAX_ATLAS_SLAB_CAPACITY {
            return Err(SeamError::OutOfMemory);
        }
        Ok(Self {
            cap: capacity,
            entries: Vec::with_capacity(capacity),
            tick: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        })
    }

    fn rebase_ticks(&mut self) {
        let mut order: Vec<(usize, u64)> = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (i, e.last_used_tick))
            .collect();
        order.sort_by_key(|&(_, t)| t);
        for (rank, (idx, _)) in order.into_iter().enumerate() {
            self.entries[idx].last_used_tick = (rank as u64) + 1;
        }
        self.tick = self.entries.len() as u64;
    }

    /// Returns a cached `8 x 16` glyph or rasterizes and inserts it with LRU eviction.
    pub fn get_or_rasterize(&mut self, ch: char, dpi_key: u16) -> [u8; GLYPH_HEIGHT] {
        if self.tick == u64::MAX {
            self.rebase_ticks();
        }
        self.tick += 1;
        let key = (ch, dpi_key);
        for entry in &mut self.entries {
            if entry.key == key {
                entry.last_used_tick = self.tick;
                self.hits = self.hits.saturating_add(1);
                return entry.bitmap;
            }
        }

        self.misses = self.misses.saturating_add(1);
        let bitmap = glyph_8x16(ch);
        let new_entry = AtlasEntry {
            key,
            bitmap,
            last_used_tick: self.tick,
        };
        if self.entries.len() == self.cap {
            let mut lru_idx = 0usize;
            let mut lru_tick = self.entries[0].last_used_tick;
            for (idx, entry) in self.entries.iter().enumerate().skip(1) {
                if entry.last_used_tick < lru_tick {
                    lru_tick = entry.last_used_tick;
                    lru_idx = idx;
                }
            }
            self.entries[lru_idx] = new_entry;
            self.evictions = self.evictions.saturating_add(1);
        } else {
            self.entries.push(new_entry);
        }
        bitmap
    }

    /// Returns current occupancy and cache counters.
    #[must_use]
    pub fn stats(&self) -> AtlasStats {
        AtlasStats {
            len: self.entries.len(),
            capacity: self.cap,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pane_epoch_and_atlas_tick_do_not_freeze_at_u64_max() -> Result<(), SeamError> {
        let mut arena = PaneEpochArena::new(WorkspaceKind::IdeFull);
        arena.pane_epochs[PaneId::Editor as usize] = u64::MAX;
        arena.next_id = u64::MAX;
        let h1 = arena.register_observer(PaneId::Editor);
        let h2 = arena.register_observer(PaneId::Editor);
        assert_ne!(h1.id, h2.id);
        assert_eq!(arena.invalidate_pane(PaneId::Editor), 2);
        assert_eq!(arena.pane_epoch(PaneId::Editor), 1);
        assert!(!arena.is_live(h1));

        let mut atlas = AtlasSlab::new(2)?;
        let _ = atlas.get_or_rasterize('A', 1);
        let _ = atlas.get_or_rasterize('B', 1);
        atlas.tick = u64::MAX;
        let _ = atlas.get_or_rasterize('A', 1);
        let _ = atlas.get_or_rasterize('C', 1);
        assert!(atlas.entries.iter().any(|e| e.key == ('A', 1)));
        assert!(atlas.entries.iter().any(|e| e.key == ('C', 1)));
        Ok(())
    }

    #[test]
    fn arena_atlas_and_observers_enforce_allocation_caps() -> Result<(), SeamError> {
        assert!(matches!(
            FrameArena::try_new(MAX_FRAME_ARENA_BYTES + 1),
            Err(SeamError::OutOfMemory)
        ));
        assert_eq!(
            FrameArena::new(usize::MAX).capacity(),
            MAX_FRAME_ARENA_BYTES
        );
        assert!(matches!(
            AtlasSlab::new(MAX_ATLAS_SLAB_CAPACITY + 1),
            Err(SeamError::OutOfMemory)
        ));

        let mut arena = PaneEpochArena::new(WorkspaceKind::IdeFull);
        for _ in 0..MAX_PANE_OBSERVERS {
            let _ = arena.try_register_observer(PaneId::Editor)?;
        }
        assert_eq!(arena.active_observer_count(), MAX_PANE_OBSERVERS);
        assert!(matches!(
            arena.try_register_observer(PaneId::Editor),
            Err(SeamError::OutOfMemory)
        ));
        let _ = arena.register_observer(PaneId::Editor);
        assert_eq!(arena.active_observer_count(), MAX_PANE_OBSERVERS);
        assert_eq!(arena.total_reclaimed(), 1);
        Ok(())
    }

    #[test]
    fn pane_epoch_arena_wrap_skips_live_observer_ids() {
        let mut arena = PaneEpochArena::new(WorkspaceKind::IdeFull);
        let first = arena.register_observer(PaneId::Editor);
        assert_eq!(first.id, 1);

        arena.next_id = u64::MAX;
        let max_handle = arena.register_observer(PaneId::Editor);
        assert_eq!(max_handle.id, u64::MAX);

        let wrapped = arena.register_observer(PaneId::Editor);
        assert_eq!(wrapped.id, 2);
        assert!(arena.is_live(first));
        assert!(arena.is_live(max_handle));
        assert!(arena.is_live(wrapped));
    }
}
