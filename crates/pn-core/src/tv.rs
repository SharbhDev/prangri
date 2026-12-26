//! TV `NormalizedTileGrid` with Tarjan SCC focus proofs, stale badges, and OLED pixel shift.

use core::fmt;
use std::collections::BTreeSet;

/// Maximum OLED pixel-shift magnitude along either axis (`6 px`).
pub const MAX_OLED_SHIFT_PX: i32 = 6;

/// Offline duration in seconds before tiles display `MutedAsh STALE` (`60 s`, `VER-SURF-49`).
pub const STALE_OFFLINE_SECS: u64 = 60;

/// Stable identifier for one logical TV tile.
pub type TileId = u32;

/// D-pad directional input on `10-foot` TV surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// One discrete spanning tile placed inside a [`NormalizedTileGrid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileSlot {
    pub id: TileId,
    pub col: u8,
    pub row: u8,
    pub col_span: u8,
    pub row_span: u8,
    pub stale: bool,
}

/// Validation errors returned by [`NormalizedTileGrid::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TvGridError {
    /// Grid columns or rows equal zero.
    ZeroDimensions,
    /// Two tiles share the same [`TileId`].
    DuplicateTileId(TileId),
    /// A tile has zero span or extends outside grid dimensions.
    OutOfBounds(TileId),
    /// Two tiles occupy the same logical cell.
    OverlappingTile(TileId),
}

impl fmt::Display for TvGridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimensions => f.write_str("TV tile grid dimensions must be non-zero"),
            Self::DuplicateTileId(id) => write!(f, "duplicate TV tile id {id}"),
            Self::OutOfBounds(id) => write!(f, "TV tile {id} is out of bounds or zero-sized"),
            Self::OverlappingTile(id) => write!(f, "TV tile {id} overlaps another tile"),
        }
    }
}

impl core::error::Error for TvGridError {}

/// Logical TV grid enforcing non-overlapping placement and Tarjan SCC reachability (`VER-SURF-50`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedTileGrid {
    cols: u8,
    rows: u8,
    tiles: Vec<TileSlot>,
    focused: Option<TileId>,
}

impl NormalizedTileGrid {
    /// Validates geometry and creates a grid focused on the lowest `(row, col)` tile.
    pub fn new(cols: u8, rows: u8, mut tiles: Vec<TileSlot>) -> Result<Self, TvGridError> {
        if cols == 0 || rows == 0 {
            return Err(TvGridError::ZeroDimensions);
        }

        let cell_count = usize::from(cols).saturating_mul(usize::from(rows));
        let mut occupied = vec![false; cell_count];
        let mut seen_ids = BTreeSet::new();

        for t in &tiles {
            if !seen_ids.insert(t.id) {
                return Err(TvGridError::DuplicateTileId(t.id));
            }
            if t.col_span == 0 || t.row_span == 0 {
                return Err(TvGridError::OutOfBounds(t.id));
            }
            let end_col = u16::from(t.col).saturating_add(u16::from(t.col_span));
            let end_row = u16::from(t.row).saturating_add(u16::from(t.row_span));
            if end_col > u16::from(cols) || end_row > u16::from(rows) {
                return Err(TvGridError::OutOfBounds(t.id));
            }
            for r in u16::from(t.row)..end_row {
                for c in u16::from(t.col)..end_col {
                    let idx = usize::from(r) * usize::from(cols) + usize::from(c);
                    if occupied[idx] {
                        return Err(TvGridError::OverlappingTile(t.id));
                    }
                    occupied[idx] = true;
                }
            }
        }

        tiles.sort_by_key(|t| (t.row, t.col, t.id));
        let focused = tiles.first().map(|t| t.id);
        Ok(Self {
            cols,
            rows,
            tiles,
            focused,
        })
    }

    /// Returns logical column count.
    #[must_use]
    pub const fn cols(&self) -> u8 {
        self.cols
    }

    /// Returns logical row count.
    #[must_use]
    pub const fn rows(&self) -> u8 {
        self.rows
    }

    /// Borrows all tiles in canonical `(row, col)` order.
    #[must_use]
    pub fn tiles(&self) -> &[TileSlot] {
        &self.tiles
    }

    /// Returns the currently focused tile ID, if any.
    #[must_use]
    pub const fn focused(&self) -> Option<TileId> {
        self.focused
    }

    /// Moves focus directly to `id` if present.
    pub fn set_focus(&mut self, id: TileId) -> bool {
        if self.tiles.iter().any(|t| t.id == id) {
            self.focused = Some(id);
            true
        } else {
            false
        }
    }

    /// Advances focus in `dir` and returns the newly focused tile ID.
    pub fn move_focus(&mut self, dir: Direction) -> Option<TileId> {
        let cur = self.focused?;
        let next = self.neighbor(cur, dir)?;
        self.focused = Some(next);
        Some(next)
    }

    /// Computes the deterministic neighbor of `from` along `dir` with `(row, col)` tie-breaking.
    #[must_use]
    pub fn neighbor(&self, from: TileId, dir: Direction) -> Option<TileId> {
        let pos = self.tiles.iter().position(|t| t.id == from)?;
        if self.tiles.len() == 1 {
            return Some(from);
        }
        let src = self.tiles[pos];
        let src_end_col = u16::from(src.col).saturating_add(u16::from(src.col_span));
        let src_end_row = u16::from(src.row).saturating_add(u16::from(src.row_span));

        let direct = self
            .tiles
            .iter()
            .filter(|t| t.id != from)
            .filter_map(|t| {
                let end_col = u16::from(t.col).saturating_add(u16::from(t.col_span));
                let end_row = u16::from(t.row).saturating_add(u16::from(t.row_span));
                let v_overlap = u16::from(t.row) < src_end_row && end_row > u16::from(src.row);
                let h_overlap = u16::from(t.col) < src_end_col && end_col > u16::from(src.col);
                match dir {
                    Direction::Right if v_overlap && u16::from(t.col) >= src_end_col => {
                        Some(((u16::from(t.col) - src_end_col), t.row, t.col, t.id))
                    }
                    Direction::Left if v_overlap && end_col <= u16::from(src.col) => {
                        Some(((u16::from(src.col) - end_col), t.row, t.col, t.id))
                    }
                    Direction::Down if h_overlap && u16::from(t.row) >= src_end_row => {
                        Some(((u16::from(t.row) - src_end_row), t.row, t.col, t.id))
                    }
                    Direction::Up if h_overlap && end_row <= u16::from(src.row) => {
                        Some(((u16::from(src.row) - end_row), t.row, t.col, t.id))
                    }
                    _ => None,
                }
            })
            .min()
            .map(|(_, _, _, id)| id);

        if direct.is_some() {
            return direct;
        }

        let wrapped = self
            .tiles
            .iter()
            .filter(|t| t.id != from)
            .filter_map(|t| {
                let end_col = u16::from(t.col).saturating_add(u16::from(t.col_span));
                let end_row = u16::from(t.row).saturating_add(u16::from(t.row_span));
                let v_overlap = u16::from(t.row) < src_end_row && end_row > u16::from(src.row);
                let h_overlap = u16::from(t.col) < src_end_col && end_col > u16::from(src.col);
                match dir {
                    Direction::Right if v_overlap => Some((u16::from(t.col), t.row, t.col, t.id)),
                    Direction::Left if v_overlap => Some((u16::MAX - end_col, t.row, t.col, t.id)),
                    Direction::Down if h_overlap => Some((u16::from(t.row), t.row, t.col, t.id)),
                    Direction::Up if h_overlap => Some((u16::MAX - end_row, t.row, t.col, t.id)),
                    _ => None,
                }
            })
            .min()
            .map(|(_, _, _, id)| id);

        if wrapped.is_some() {
            return wrapped;
        }

        // Deterministic cyclic fallback over `(row, col)` sorted order.
        let n = self.tiles.len();
        let next_idx = match dir {
            Direction::Right | Direction::Down => (pos + 1) % n,
            Direction::Left | Direction::Up => {
                if pos == 0 {
                    n - 1
                } else {
                    pos - 1
                }
            }
        };
        self.tiles.get(next_idx).map(|t| t.id)
    }

    fn build_cell_owner(&self) -> Vec<Option<usize>> {
        let cols = usize::from(self.cols);
        let rows = usize::from(self.rows);
        let mut owner = vec![None; cols.saturating_mul(rows)];
        for (idx, t) in self.tiles.iter().enumerate() {
            let r_start = usize::from(t.row);
            let r_end = r_start.saturating_add(usize::from(t.row_span)).min(rows);
            let c_start = usize::from(t.col);
            let c_end = c_start.saturating_add(usize::from(t.col_span)).min(cols);
            for r in r_start..r_end {
                let row_off = r * cols;
                for c in c_start..c_end {
                    owner[row_off + c] = Some(idx);
                }
            }
        }
        owner
    }

    fn neighbor_idx_indexed(
        &self,
        pos: usize,
        dir: Direction,
        cell_owner: &[Option<usize>],
    ) -> usize {
        let n = self.tiles.len();
        if n <= 1 {
            return pos;
        }
        let cols = usize::from(self.cols);
        let rows = usize::from(self.rows);
        let src = self.tiles[pos];
        let src_col = usize::from(src.col);
        let src_row = usize::from(src.row);
        let src_end_col = src_col.saturating_add(usize::from(src.col_span)).min(cols);
        let src_end_row = src_row.saturating_add(usize::from(src.row_span)).min(rows);

        match dir {
            Direction::Right => {
                for c in (src_end_col..cols).chain(0..src_col) {
                    let mut best: Option<((u8, u8, TileId), usize)> = None;
                    for r in src_row..src_end_row {
                        if let Some(idx) = cell_owner[r * cols + c]
                            && idx != pos
                        {
                            let t = self.tiles[idx];
                            let key = (t.row, t.col, t.id);
                            if best.is_none_or(|(bk, _)| key < bk) {
                                best = Some((key, idx));
                            }
                        }
                    }
                    if let Some((_, idx)) = best {
                        return idx;
                    }
                }
                (pos + 1) % n
            }
            Direction::Left => {
                for c in (0..src_col).rev().chain((src_end_col..cols).rev()) {
                    let mut best: Option<((u8, u8, TileId), usize)> = None;
                    for r in src_row..src_end_row {
                        if let Some(idx) = cell_owner[r * cols + c]
                            && idx != pos
                        {
                            let t = self.tiles[idx];
                            let key = (t.row, t.col, t.id);
                            if best.is_none_or(|(bk, _)| key < bk) {
                                best = Some((key, idx));
                            }
                        }
                    }
                    if let Some((_, idx)) = best {
                        return idx;
                    }
                }
                if pos == 0 { n - 1 } else { pos - 1 }
            }
            Direction::Down => {
                for r in (src_end_row..rows).chain(0..src_row) {
                    let mut best: Option<((u8, u8, TileId), usize)> = None;
                    let row_off = r * cols;
                    for c in src_col..src_end_col {
                        if let Some(idx) = cell_owner[row_off + c]
                            && idx != pos
                        {
                            let t = self.tiles[idx];
                            let key = (t.row, t.col, t.id);
                            if best.is_none_or(|(bk, _)| key < bk) {
                                best = Some((key, idx));
                            }
                        }
                    }
                    if let Some((_, idx)) = best {
                        return idx;
                    }
                }
                (pos + 1) % n
            }
            Direction::Up => {
                for r in (0..src_row).rev().chain((src_end_row..rows).rev()) {
                    let mut best: Option<((u8, u8, TileId), usize)> = None;
                    let row_off = r * cols;
                    for c in src_col..src_end_col {
                        if let Some(idx) = cell_owner[row_off + c]
                            && idx != pos
                        {
                            let t = self.tiles[idx];
                            let key = (t.row, t.col, t.id);
                            if best.is_none_or(|(bk, _)| key < bk) {
                                best = Some((key, idx));
                            }
                        }
                    }
                    if let Some((_, idx)) = best {
                        return idx;
                    }
                }
                if pos == 0 { n - 1 } else { pos - 1 }
            }
        }
    }

    /// Counts strongly connected components in the D-pad focus graph using iterative Tarjan SCC.
    #[must_use]
    pub fn tarjan_scc_count(&self) -> usize {
        let n = self.tiles.len();
        if n == 0 {
            return 0;
        }

        let cell_owner = self.build_cell_owner();
        let mut adj: Vec<[usize; 4]> = Vec::with_capacity(n);
        for pos in 0..n {
            adj.push([
                self.neighbor_idx_indexed(pos, Direction::Up, &cell_owner),
                self.neighbor_idx_indexed(pos, Direction::Down, &cell_owner),
                self.neighbor_idx_indexed(pos, Direction::Left, &cell_owner),
                self.neighbor_idx_indexed(pos, Direction::Right, &cell_owner),
            ]);
        }

        let mut index = 0usize;
        let mut indices: Vec<Option<usize>> = vec![None; n];
        let mut lowlink = vec![0usize; n];
        let mut on_stack = vec![false; n];
        let mut tarjan_stack: Vec<usize> = Vec::new();
        let mut call_stack: Vec<(usize, usize)> = Vec::new();
        let mut scc_count = 0usize;

        for start in 0..n {
            if indices[start].is_some() {
                continue;
            }
            indices[start] = Some(index);
            lowlink[start] = index;
            index = index.saturating_add(1);
            tarjan_stack.push(start);
            on_stack[start] = true;
            call_stack.push((start, 0));

            while let Some((v, edge_pos)) = call_stack.last_mut() {
                let v = *v;
                if *edge_pos < 4 {
                    let w = adj[v][*edge_pos];
                    *edge_pos += 1;
                    if indices[w].is_none() {
                        indices[w] = Some(index);
                        lowlink[w] = index;
                        index = index.saturating_add(1);
                        tarjan_stack.push(w);
                        on_stack[w] = true;
                        call_stack.push((w, 0));
                    } else if on_stack[w]
                        && let Some(w_idx) = indices[w]
                    {
                        lowlink[v] = lowlink[v].min(w_idx);
                    }
                } else {
                    let _ = call_stack.pop();
                    if Some(lowlink[v]) == indices[v] {
                        while let Some(w) = tarjan_stack.pop() {
                            on_stack[w] = false;
                            if w == v {
                                break;
                            }
                        }
                        scc_count = scc_count.saturating_add(1);
                    }
                    if let Some(&(parent, _)) = call_stack.last() {
                        lowlink[parent] = lowlink[parent].min(lowlink[v]);
                    }
                }
            }
        }
        scc_count
    }

    /// Reports whether the grid is empty or all tiles form one strongly connected component.
    #[must_use]
    pub fn is_strongly_connected(&self) -> bool {
        self.tiles.is_empty() || self.tarjan_scc_count() == 1
    }

    /// Updates `stale` flags after `offline_secs` while preserving the focused tile (`VER-SURF-49`).
    pub fn update_offline_duration(&mut self, offline_secs: u64) {
        let is_stale = offline_secs >= STALE_OFFLINE_SECS;
        for tile in &mut self.tiles {
            tile.stale = is_stale;
        }
    }
}

/// Computes a deterministic OLED pixel shift clamped to `[-6, 6]` and the `5%` overscan inset.
#[must_use]
pub fn oled_shift_px(tick: u64, width: u32, height: u32) -> (i32, i32) {
    let inset = (width / 20).min(height / 20);
    let max_shift = i32::try_from(inset)
        .unwrap_or(MAX_OLED_SHIFT_PX)
        .min(MAX_OLED_SHIFT_PX);
    if max_shift <= 0 {
        return (0, 0);
    }

    let phase_x = (tick % 16) as i32;
    let phase_y = ((tick / 4) % 16) as i32;
    let tri = |p: i32| -> i32 {
        let wave = match p {
            0..=4 => p,
            5..=12 => 8 - p,
            _ => p - 16,
        };
        wave.clamp(-4, 4)
    };
    let dx = (tri(phase_x) * 3 / 2).clamp(-max_shift, max_shift);
    let dy = (tri(phase_y) * 3 / 2).clamp(-max_shift, max_shift);
    (dx, dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbor_handles_row_and_col_255_without_u8_truncation() -> Result<(), TvGridError> {
        let tiles = vec![
            TileSlot {
                id: 1,
                col: 253,
                row: 254,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 2,
                col: 254,
                row: 254,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 3,
                col: 253,
                row: 253,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
        ];
        let grid = NormalizedTileGrid::new(255, 255, tiles)?;
        assert_eq!(grid.neighbor(1, Direction::Right), Some(2));
        assert_eq!(grid.neighbor(2, Direction::Left), Some(1));
        assert_eq!(grid.neighbor(3, Direction::Down), Some(1));
        assert_eq!(grid.neighbor(1, Direction::Up), Some(3));
        Ok(())
    }

    #[test]
    fn indexed_neighbor_matches_reference_across_irregular_spanning_grids()
    -> Result<(), TvGridError> {
        let tiles = vec![
            TileSlot {
                id: 10,
                col: 0,
                row: 0,
                col_span: 2,
                row_span: 3,
                stale: false,
            },
            TileSlot {
                id: 11,
                col: 2,
                row: 0,
                col_span: 3,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 12,
                col: 3,
                row: 1,
                col_span: 1,
                row_span: 2,
                stale: false,
            },
            TileSlot {
                id: 13,
                col: 5,
                row: 2,
                col_span: 2,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 14,
                col: 1,
                row: 4,
                col_span: 2,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 15,
                col: 6,
                row: 5,
                col_span: 1,
                row_span: 2,
                stale: false,
            },
        ];
        let grid = NormalizedTileGrid::new(8, 8, tiles)?;
        let owner = grid.build_cell_owner();
        for (pos, tile) in grid.tiles().iter().enumerate() {
            for dir in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                let indexed_id = grid.tiles()[grid.neighbor_idx_indexed(pos, dir, &owner)].id;
                assert_eq!(
                    Some(indexed_id),
                    grid.neighbor(tile.id, dir),
                    "mismatch for tile {} dir {:?}",
                    tile.id,
                    dir
                );
            }
        }
        assert!(grid.tarjan_scc_count() >= 1);
        Ok(())
    }

    #[test]
    fn iterative_tarjan_handles_64x64_and_deep_chain_without_stack_overflow()
    -> Result<(), TvGridError> {
        let mut dense = Vec::with_capacity(64 * 64);
        let mut id = 1u32;
        for r in 0..64u8 {
            for c in 0..64u8 {
                dense.push(TileSlot {
                    id,
                    col: c,
                    row: r,
                    col_span: 1,
                    row_span: 1,
                    stale: false,
                });
                id += 1;
            }
        }
        let dense_grid = NormalizedTileGrid::new(64, 64, dense)?;
        assert_eq!(dense_grid.tarjan_scc_count(), 1);
        assert!(dense_grid.is_strongly_connected());

        let mut chain = Vec::with_capacity(255 * 4);
        id = 1;
        for r in 0..4u8 {
            for c in 0..255u8 {
                chain.push(TileSlot {
                    id,
                    col: c,
                    row: r,
                    col_span: 1,
                    row_span: 1,
                    stale: false,
                });
                id += 1;
            }
        }
        let chain_grid = NormalizedTileGrid::new(255, 4, chain)?;
        assert_eq!(chain_grid.tarjan_scc_count(), 1);
        assert!(chain_grid.is_strongly_connected());
        Ok(())
    }
}
