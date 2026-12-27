//! Zero-dependency widget input event vocabulary shared across Prangri layers.

/// Stable widget identifier used by retained shells, focus scopes, and hit maps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WidgetId(pub u64);

/// Modifier flags carried by keyboard and pointer events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl KeyModifiers {
    /// Returns modifiers with no flags active.
    #[must_use]
    pub const fn none() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }
}

/// Normalized keyboard key mirroring `pn_sbc::KeyEvent` plus `F6` landmark navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WidgetKey {
    Char(char),
    Enter,
    Backspace,
    Tab,
    BackTab,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Ctrl(u8),
    F6,
}

/// Input modality that triggered the current focus state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FocusModality {
    Pointer,
    Keyboard,
    #[default]
    Programmatic,
}

/// Mouse or touch pointer button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
}

/// UTF-8 byte range highlighting one IME preedit clause.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImeClauseRange {
    pub start: usize,
    pub end: usize,
    pub selected: bool,
}

/// Normalized host-to-widget event consumed by Layer 1 primitives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WidgetEvent {
    Key {
        key: WidgetKey,
        modifiers: KeyModifiers,
        now_ms: u64,
    },
    PointerDown {
        x: i32,
        y: i32,
        button: PointerButton,
        now_ms: u64,
    },
    PointerMove {
        x: i32,
        y: i32,
        now_ms: u64,
    },
    PointerUp {
        x: i32,
        y: i32,
        button: PointerButton,
        now_ms: u64,
    },
    PointerCancel {
        now_ms: u64,
    },
    Wheel {
        x: i32,
        y: i32,
        delta_x: i32,
        delta_y: i32,
        now_ms: u64,
    },
    ImePreedit {
        text: String,
        clauses: Vec<ImeClauseRange>,
        cursor_byte: usize,
    },
    ImeCommit {
        text: String,
        now_ms: u64,
    },
    ImeCancel,
    Paste {
        text: String,
        now_ms: u64,
    },
    FocusChanged {
        focused: Option<WidgetId>,
    },
}
