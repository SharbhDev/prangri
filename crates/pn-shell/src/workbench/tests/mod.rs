use super::*;

use pn_core::{
    A11yRole, DirtyReason, DisplayOp, FidelityMode, FidelityPressureEvent, OverlayEntry,
    OverlayLayer, Rect, RenderBand, SafetyDecision, WidgetId,
};
use pn_platform::{ClipboardPayload, KeyAction, KeyChord};
use pn_sbc::KeyEvent;
use pn_widgets::ModalConfirmInput;

#[cfg(miri)]
pub(super) const TEST_WB_W: u32 = 128;
#[cfg(not(miri))]
pub(super) const TEST_WB_W: u32 = 640;

#[cfg(miri)]
pub(super) const TEST_WB_H: u32 = 80;
#[cfg(not(miri))]
pub(super) const TEST_WB_H: u32 = 360;

mod dtn;
mod frame;
mod input;
mod intents;
mod modals;
mod optical;
mod posture;
mod posture_fail_closed;
mod turn0_hint;
