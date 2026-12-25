//! TV `NormalizedTileGrid` with Tarjan SCC focus proofs, stale badges, and OLED pixel shift.

use core::fmt;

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

        for i in 0..tiles.len() {
            let t = tiles[i];
            for prior in &tiles[..i] {
                if prior.id == t.id {
                    return Err(TvGridError::DuplicateTileId(t.id));
                }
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

    /// Counts strongly connected components in the D-pad focus graph using Tarjan's algorithm.
    #[must_use]
    pub fn tarjan_scc_count(&self) -> usize {
        let n = self.tiles.len();
        if n == 0 {
            return 0;
        }

        let mut adj: Vec<Vec<usize>> = Vec::with_capacity(n);
        for tile in &self.tiles {
            let mut edges = Vec::with_capacity(4);
            for dir in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                if let Some(target_id) = self.neighbor(tile.id, dir)
                    && let Some(target_idx) = self.tiles.iter().position(|t| t.id == target_id)
                {
                    edges.push(target_idx);
                }
            }
            adj.push(edges);
        }

        let mut state = TarjanState {
            index: 0,
            indices: vec![None; n],
            lowlink: vec![0; n],
            on_stack: vec![false; n],
            stack: Vec::new(),
            scc_count: 0,
        };
        for v in 0..n {
            if state.indices[v].is_none() {
                tarjan_visit(v, &adj, &mut state);
            }
        }
        state.scc_count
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

struct TarjanState {
    index: usize,
    indices: Vec<Option<usize>>,
    lowlink: Vec<usize>,
    on_stack: Vec<bool>,
    stack: Vec<usize>,
    scc_count: usize,
}

fn tarjan_visit(v: usize, adj: &[Vec<usize>], st: &mut TarjanState) {
    let cur = st.index;
    st.index = st.index.saturating_add(1);
    st.indices[v] = Some(cur);
    st.lowlink[v] = cur;
    st.stack.push(v);
    st.on_stack[v] = true;

    for &w in &adj[v] {
        if st.indices[w].is_none() {
            tarjan_visit(w, adj, st);
            st.lowlink[v] = st.lowlink[v].min(st.lowlink[w]);
        } else if st.on_stack[w]
            && let Some(w_idx) = st.indices[w]
        {
            st.lowlink[v] = st.lowlink[v].min(w_idx);
        }
    }

    if Some(st.lowlink[v]) == st.indices[v] {
        while let Some(w) = st.stack.pop() {
            st.on_stack[w] = false;
            if w == v {
                break;
            }
        }
        st.scc_count = st.scc_count.saturating_add(1);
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
}
