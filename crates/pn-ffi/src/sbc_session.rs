//! Host-independent kiosk session state machine for `pn-ffi --features sbc-kms`.
//!
//! The machine decides the order of DRM master, VT switch, and restore actions.
//! The Linux runtime executes the actions. Contract tests run on every host OS.

/// Linux `SIGINT`.
pub const SIGINT: u32 = 2;
/// Linux `SIGUSR1`. The VT layer sends it when the user switches away.
pub const SIGUSR1: u32 = 10;
/// Linux `SIGUSR2`. The VT layer sends it when the user switches back.
pub const SIGUSR2: u32 = 12;
/// Linux `SIGTERM`.
pub const SIGTERM: u32 = 15;
/// `poll` timeout for the kiosk run loop. `-1` blocks until an event: zero periodic timers.
pub const RUN_POLL_TIMEOUT_MS: i32 = -1;

/// Session-level meaning of one received signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionSignal {
    /// `SIGTERM` or `SIGINT`: shut down cleanly.
    Terminate,
    /// `SIGUSR1`: the kernel asks the session to release the VT.
    VtRelease,
    /// `SIGUSR2`: the kernel gives the VT back to the session.
    VtAcquire,
}

/// Maps a Linux signal number to a [`SessionSignal`].
#[must_use]
pub const fn classify_signal(signo: u32) -> Option<SessionSignal> {
    match signo {
        SIGTERM | SIGINT => Some(SessionSignal::Terminate),
        SIGUSR1 => Some(SessionSignal::VtRelease),
        SIGUSR2 => Some(SessionSignal::VtAcquire),
        _ => None,
    }
}

/// One side effect that the Linux runtime executes in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionAction {
    /// Call `DRM_IOCTL_SET_MASTER`.
    SetMaster,
    /// Call `DRM_IOCTL_DROP_MASTER`.
    DropMaster,
    /// Call `VT_RELDISP(1)` to allow the switch away.
    AckVtRelease,
    /// Call `VT_RELDISP(VT_ACKACQ)` to confirm the switch back.
    AckVtAcquire,
    /// Program the CRTC with `SETCRTC` and present a full frame.
    Modeset,
    /// Present the next frame with an asynchronous page flip.
    Repaint,
    /// Restore the CRTC state saved before the first modeset.
    RestoreCrtc,
    /// Restore the saved VT mode, display mode, and keyboard mode.
    RestoreVt,
    /// Leave the event loop.
    Exit,
}

/// Kiosk session state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KioskSession {
    active: bool,
    exiting: bool,
    flip_pending: bool,
    dirty: bool,
}

impl Default for KioskSession {
    fn default() -> Self {
        Self::new()
    }
}

impl KioskSession {
    /// Returns a session that owns the VT and DRM master.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            active: true,
            exiting: false,
            flip_pending: false,
            dirty: false,
        }
    }

    /// Returns `true` while the session owns the VT and DRM master.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Returns `true` after the shutdown sequence started.
    #[must_use]
    pub const fn is_exiting(&self) -> bool {
        self.exiting
    }

    /// Returns the actions for the first frame.
    pub fn start(&mut self) -> Vec<SessionAction> {
        if self.exiting || !self.active {
            return Vec::new();
        }
        vec![SessionAction::Modeset]
    }

    /// Returns the actions for one received signal.
    pub fn on_signal(&mut self, signal: SessionSignal) -> Vec<SessionAction> {
        if self.exiting {
            return Vec::new();
        }
        match signal {
            SessionSignal::Terminate => self.shutdown(),
            SessionSignal::VtRelease => {
                if self.active {
                    self.active = false;
                    // A queued flip is void after the switch; the acquire modeset repaints all.
                    self.flip_pending = false;
                    self.dirty = false;
                    vec![SessionAction::DropMaster, SessionAction::AckVtRelease]
                } else {
                    vec![SessionAction::AckVtRelease]
                }
            }
            SessionSignal::VtAcquire => {
                if self.active {
                    vec![SessionAction::AckVtAcquire]
                } else {
                    self.active = true;
                    vec![
                        SessionAction::AckVtAcquire,
                        SessionAction::SetMaster,
                        SessionAction::Modeset,
                    ]
                }
            }
        }
    }

    /// Returns the actions for `key_count` decoded keys.
    ///
    /// The first input repaints with an asynchronous flip. Input that arrives
    /// while that flip is pending marks the frame dirty and waits for the flip.
    pub fn on_input(&mut self, key_count: usize) -> Vec<SessionAction> {
        if self.exiting || !self.active || key_count == 0 {
            return Vec::new();
        }
        if self.flip_pending {
            self.dirty = true;
            return Vec::new();
        }
        self.flip_pending = true;
        vec![SessionAction::Repaint]
    }

    /// Returns the actions for one DRM flip-complete event.
    pub fn on_flip_complete(&mut self) -> Vec<SessionAction> {
        self.flip_pending = false;
        if self.exiting || !self.active || !self.dirty {
            return Vec::new();
        }
        self.dirty = false;
        self.flip_pending = true;
        vec![SessionAction::Repaint]
    }

    /// Returns the shutdown sequence once. Error and panic paths call it too.
    ///
    /// The CRTC restore needs DRM master, so it comes before `DropMaster`. A
    /// session that switched away does not own the display and restores only
    /// the console.
    pub fn shutdown(&mut self) -> Vec<SessionAction> {
        if self.exiting {
            return Vec::new();
        }
        self.exiting = true;
        if self.active {
            self.active = false;
            vec![
                SessionAction::RestoreCrtc,
                SessionAction::DropMaster,
                SessionAction::RestoreVt,
                SessionAction::Exit,
            ]
        } else {
            vec![SessionAction::RestoreVt, SessionAction::Exit]
        }
    }
}
