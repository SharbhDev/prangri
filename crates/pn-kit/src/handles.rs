//! Generational `8 B` handle tables and fail-closed `KitError` for `pn-kit`.

#![forbid(unsafe_code)]

use core::fmt;
use core::marker::PhantomData;

use pn_core::theme::ThemeValidationError;
use pn_core::theme_pack::ThemePackError;

/// Hard capacity cap on live host surfaces registered in `pn-kit`.
pub const MAX_KIT_SURFACES: usize = 16;
/// Hard capacity cap on live widget handles registered in `pn-kit`.
pub const MAX_KIT_WIDGETS: usize = 4_096;
/// Hard capacity cap on live theme slots registered in `pn-kit`.
pub const MAX_KIT_THEMES: usize = 32;
/// Hard capacity cap on live timer slots registered in `pn-kit`.
pub const MAX_KIT_TIMERS: usize = 64;

/// Copyable `8 B` generational handle preventing dangling or forged references.
#[repr(C)]
#[derive(Debug)]
pub struct KitHandle<T> {
    pub index: u32,
    pub generation: u32,
    _marker: PhantomData<fn() -> T>,
}

const _: () = assert!(core::mem::size_of::<KitHandle<()>>() == 8);

impl<T> Clone for KitHandle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for KitHandle<T> {}

impl<T> PartialEq for KitHandle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.generation == other.generation
    }
}

impl<T> Eq for KitHandle<T> {}

impl<T> core::hash::Hash for KitHandle<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.generation.hash(state);
    }
}

impl<T> KitHandle<T> {
    /// Constructs a handle with explicit `index` and non-zero `generation`.
    #[must_use]
    pub const fn new(index: u32, generation: u32) -> Self {
        Self {
            index,
            generation,
            _marker: PhantomData,
        }
    }
}

/// Fail-closed error returned by `pn-kit` handles and backend drivers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitError {
    CapacityExceeded { max: usize },
    StaleHandle,
    InvalidSurface,
    ThemeRejected(ThemeValidationError),
    ThemePackInvalid(ThemePackError),
    ProtectedBuiltin,
    DriverUnavailable,
    WindowFeatureDisabled,
    WindowFailed,
}

impl fmt::Display for KitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { max } => write!(f, "pn-kit table capacity {max} exceeded"),
            Self::StaleHandle => f.write_str("stale or invalid pn-kit handle"),
            Self::InvalidSurface => f.write_str("invalid surface dimensions or configuration"),
            Self::ThemeRejected(err) => write!(f, "theme rejected: {err}"),
            Self::ThemePackInvalid(err) => write!(f, "theme pack invalid: {err}"),
            Self::ProtectedBuiltin => f.write_str("cannot remove built-in theme handle"),
            Self::DriverUnavailable => f.write_str("backend driver unavailable"),
            Self::WindowFeatureDisabled => f.write_str(
                "pn-kit feature 'window' is not enabled; run: cargo add pn-kit --features window --vers <alpha>",
            ),
            Self::WindowFailed => {
                f.write_str("desktop window initialization, presentation, or receipt I/O failed")
            }
        }
    }
}

impl core::error::Error for KitError {}

/// Fixed-capacity generational slot table with `0` reserved as an invalid generation.
#[derive(Clone, Debug)]
pub struct HandleTable<T, const CAP: usize> {
    slots: Vec<Option<T>>,
    generations: Vec<u32>,
    live: usize,
}

impl<T, const CAP: usize> Default for HandleTable<T, CAP> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const CAP: usize> HandleTable<T, CAP> {
    /// Creates an empty handle table capped at `CAP` entries.
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            generations: Vec::new(),
            live: 0,
        }
    }

    /// Returns the hard capacity cap.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        CAP
    }

    /// Returns the count of live entries.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.live
    }

    /// Reports whether zero live entries are stored.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.live == 0
    }

    /// Inserts `value` and returns its generational handle, failing closed at `CAP`.
    pub fn insert(&mut self, value: T) -> Result<KitHandle<T>, KitError> {
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if slot.is_none() {
                let gen_id = self.generations[idx];
                let idx_u32 =
                    u32::try_from(idx).map_err(|_| KitError::CapacityExceeded { max: CAP })?;
                *slot = Some(value);
                self.live = self.live.saturating_add(1);
                return Ok(KitHandle::new(idx_u32, gen_id));
            }
        }
        if self.slots.len() >= CAP {
            return Err(KitError::CapacityExceeded { max: CAP });
        }
        let idx = self.slots.len();
        let idx_u32 = u32::try_from(idx).map_err(|_| KitError::CapacityExceeded { max: CAP })?;
        self.slots.push(Some(value));
        self.generations.push(1);
        self.live = self.live.saturating_add(1);
        Ok(KitHandle::new(idx_u32, 1))
    }

    /// Removes every live entry matching `predicate`, bumping each slot's generation.
    pub fn remove_where<F: FnMut(&T) -> bool>(&mut self, mut predicate: F) -> usize {
        let mut removed = 0usize;
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if let Some(value) = slot.as_ref()
                && predicate(value)
            {
                *slot = None;
                let next = self.generations[idx].wrapping_add(1);
                self.generations[idx] = if next == 0 { 1 } else { next };
                self.live = self.live.saturating_sub(1);
                removed = removed.saturating_add(1);
            }
        }
        removed
    }

    /// Removes and returns every live `(handle, value)` matching `predicate`, bumping each slot's generation.
    pub fn drain_where<F: FnMut(&T) -> bool>(
        &mut self,
        mut predicate: F,
    ) -> Vec<(KitHandle<T>, T)> {
        let mut drained = Vec::new();
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if let Some(value) = slot.as_ref()
                && predicate(value)
            {
                let gen_id = self.generations[idx];
                if let (Ok(idx_u32), Some(taken)) = (u32::try_from(idx), slot.take()) {
                    let next = gen_id.wrapping_add(1);
                    self.generations[idx] = if next == 0 { 1 } else { next };
                    self.live = self.live.saturating_sub(1);
                    drained.push((KitHandle::new(idx_u32, gen_id), taken));
                }
            }
        }
        drained
    }

    /// Iterates over all live `(handle, value)` entries in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (KitHandle<T>, &T)> {
        self.slots.iter().enumerate().filter_map(|(idx, slot)| {
            let value = slot.as_ref()?;
            let idx_u32 = u32::try_from(idx).ok()?;
            let gen_id = *self.generations.get(idx)?;
            Some((KitHandle::new(idx_u32, gen_id), value))
        })
    }

    /// Resolves a live handle immutably, rejecting zeroed or stale generations.
    #[must_use]
    pub fn get(&self, handle: KitHandle<T>) -> Option<&T> {
        if handle.generation == 0 {
            return None;
        }
        let Ok(idx) = usize::try_from(handle.index) else {
            return None;
        };
        if self.generations.get(idx).copied() != Some(handle.generation) {
            return None;
        }
        self.slots.get(idx)?.as_ref()
    }

    /// Resolves a live handle mutably, rejecting zeroed or stale generations.
    pub fn get_mut(&mut self, handle: KitHandle<T>) -> Option<&mut T> {
        if handle.generation == 0 {
            return None;
        }
        let Ok(idx) = usize::try_from(handle.index) else {
            return None;
        };
        if self.generations.get(idx).copied() != Some(handle.generation) {
            return None;
        }
        self.slots.get_mut(idx)?.as_mut()
    }

    /// Removes `handle`, bumping its slot generation (wrapping past `0`).
    pub fn remove(&mut self, handle: KitHandle<T>) -> Result<T, KitError> {
        if handle.generation == 0 {
            return Err(KitError::StaleHandle);
        }
        let Ok(idx) = usize::try_from(handle.index) else {
            return Err(KitError::StaleHandle);
        };
        if self.generations.get(idx).copied() != Some(handle.generation) {
            return Err(KitError::StaleHandle);
        }
        let value = self
            .slots
            .get_mut(idx)
            .and_then(Option::take)
            .ok_or(KitError::StaleHandle)?;
        let next = self.generations[idx].wrapping_add(1);
        self.generations[idx] = if next == 0 { 1 } else { next };
        self.live = self.live.saturating_sub(1);
        Ok(value)
    }
}
