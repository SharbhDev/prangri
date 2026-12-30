//! Wayland text-input-v3 client session and Unix transport.

use super::*;

pub(super) fn validate_preedit_cursor(
    text: &str,
    cursor_begin: i32,
    cursor_end: i32,
) -> Result<(), OsLeafError> {
    if cursor_begin == -1 && cursor_end == -1 {
        return Ok(());
    }
    let len = text.len();
    let Ok(begin) = usize::try_from(cursor_begin) else {
        return Err(OsLeafError::OutOfBounds { offset: 0, len });
    };
    let Ok(end) = usize::try_from(cursor_end) else {
        return Err(OsLeafError::OutOfBounds { offset: begin, len });
    };
    if begin > len {
        return Err(OsLeafError::OutOfBounds { offset: begin, len });
    }
    if end > len || begin > end {
        return Err(OsLeafError::OutOfBounds { offset: end, len });
    }
    if !text.is_char_boundary(begin) || !text.is_char_boundary(end) {
        return Err(OsLeafError::InvalidUtf8);
    }
    Ok(())
}

/// Bounded streaming frame reassembler for little-endian Wayland `zwp_text_input_v3` messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaylandWireFrameBuffer {
    pub(super) buf: Vec<u8>,
}

impl WaylandWireFrameBuffer {
    /// Creates an empty Wayland wire frame buffer.
    #[must_use]
    pub const fn new() -> Self {
        Self { buf: Vec::new() }
    }

    /// Returns the number of unconsumed bytes currently buffered.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }

    /// Clears all buffered bytes.
    pub fn clear(&mut self) {
        self.buf.clear();
    }

    /// Appends received wire bytes, failing closed without mutation if the buffer bound is exceeded.
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<(), OsLeafError> {
        let next_len = self
            .buf
            .len()
            .checked_add(chunk.len())
            .ok_or(OsLeafError::BufferOverflow)?;
        if next_len > MAX_WIRE_BUFFER_BYTES {
            return Err(OsLeafError::BufferOverflow);
        }
        self.buf.extend_from_slice(chunk);
        Ok(())
    }

    /// Extracts the next complete Wayland wire frame when available.
    ///
    /// Clears the buffer and returns [`OsLeafError::DeclaredLengthMismatch`] on invalid headers.
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, OsLeafError> {
        let Some(word1_bytes) = self.buf.get(4..8) else {
            return Ok(None);
        };
        let Ok(word1_arr): Result<[u8; 4], _> = word1_bytes.try_into() else {
            return Ok(None);
        };
        let word1 = u32::from_le_bytes(word1_arr);
        let declared_len = (word1 >> 16) as usize;
        if declared_len < 8
            || !declared_len.is_multiple_of(4)
            || declared_len > MAX_WIRE_FRAME_BYTES
        {
            self.buf.clear();
            return Err(OsLeafError::DeclaredLengthMismatch);
        }
        if self.buf.len() < declared_len {
            return Ok(None);
        }
        let frame = self.buf.drain(..declared_len).collect();
        Ok(Some(frame))
    }
}

/// Client-side Wayland `zwp_text_input_v3` session combining outbound framing and inbound reassembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaylandTi3ClientSession {
    pub(super) object_id: u32,
    pub(super) state: WaylandTextInputV3,
    pub(super) rx: WaylandWireFrameBuffer,
    pub(super) tx_queue: Vec<Vec<u8>>,
    pub(super) commit_serial: u32,
}

impl WaylandTi3ClientSession {
    /// Creates a new client session for a non-zero Wayland `zwp_text_input_v3` object ID.
    pub fn new(object_id: u32, enabled: bool, initial_serial: u32) -> Result<Self, OsLeafError> {
        if object_id == 0 {
            return Err(OsLeafError::InvalidObjectId);
        }
        Ok(Self {
            object_id,
            state: WaylandTextInputV3::new(enabled, initial_serial),
            rx: WaylandWireFrameBuffer::new(),
            tx_queue: Vec::new(),
            commit_serial: 0,
        })
    }

    /// Returns the Wayland object ID bound to this session.
    #[must_use]
    pub const fn object_id(&self) -> u32 {
        self.object_id
    }

    /// Returns the number of client `commit` requests queued by this session.
    #[must_use]
    pub const fn commit_serial(&self) -> u32 {
        self.commit_serial
    }

    /// Returns the number of outbound frames currently waiting to flush.
    #[must_use]
    pub fn pending_outbound_frames(&self) -> usize {
        self.tx_queue.len()
    }

    /// Returns the number of unconsumed inbound wire bytes currently buffered.
    #[must_use]
    pub fn buffered_rx_len(&self) -> usize {
        self.rx.buffered_len()
    }

    /// Returns the underlying double-buffered [`WaylandTextInputV3`] state machine.
    #[must_use]
    pub const fn state(&self) -> &WaylandTextInputV3 {
        &self.state
    }

    pub(super) fn queue_batch(
        &mut self,
        reqs: &[WaylandTi3WireRequest],
    ) -> Result<(), OsLeafError> {
        let next_count = self
            .tx_queue
            .len()
            .checked_add(reqs.len())
            .ok_or(OsLeafError::BufferOverflow)?;
        if next_count > MAX_OUTBOUND_QUEUE_FRAMES {
            return Err(OsLeafError::BufferOverflow);
        }
        let mut encoded = Vec::with_capacity(reqs.len());
        for req in reqs {
            encoded.push(encode_wayland_ti3_request(self.object_id, req)?);
        }
        for req in reqs {
            match req {
                WaylandTi3WireRequest::Enable => self.state.set_enabled(true),
                WaylandTi3WireRequest::Disable => self.state.set_enabled(false),
                WaylandTi3WireRequest::Commit => {
                    self.commit_serial = self.commit_serial.wrapping_add(1);
                }
                _ => {}
            }
        }
        self.tx_queue.extend(encoded);
        Ok(())
    }

    /// Encodes and queues one client `zwp_text_input_v3` request fail-closed.
    pub fn queue_request(&mut self, req: &WaylandTi3WireRequest) -> Result<(), OsLeafError> {
        self.queue_batch(core::slice::from_ref(req))
    }

    /// Atomically queues `enable` followed by `commit`.
    pub fn enable_and_commit(&mut self) -> Result<(), OsLeafError> {
        self.queue_batch(&[WaylandTi3WireRequest::Enable, WaylandTi3WireRequest::Commit])
    }

    /// Atomically queues `disable` followed by `commit`, clearing active preedit for Vim Normal mode.
    pub fn disable_and_commit(&mut self) -> Result<(), OsLeafError> {
        self.queue_batch(&[
            WaylandTi3WireRequest::Disable,
            WaylandTi3WireRequest::Commit,
        ])
    }

    /// Atomically queues `set_surrounding_text`, `set_cursor_rectangle`, and `commit`.
    pub fn sync_surrounding_and_caret(
        &mut self,
        text: &str,
        cursor: i32,
        anchor: i32,
        caret: OsCaretRect,
    ) -> Result<(), OsLeafError> {
        self.queue_batch(&[
            WaylandTi3WireRequest::SetSurroundingText {
                text: text.to_owned(),
                cursor,
                anchor,
            },
            WaylandTi3WireRequest::SetCursorRectangle {
                x: caret.x,
                y: caret.y,
                width: caret.w,
                height: caret.h,
            },
            WaylandTi3WireRequest::Commit,
        ])
    }

    /// Returns a flattened copy of queued outbound frames without draining the queue.
    #[must_use]
    pub fn peek_outbound_bytes(&self) -> Vec<u8> {
        let total = self.tx_queue.iter().map(Vec::len).sum();
        let mut out = Vec::with_capacity(total);
        for frame in &self.tx_queue {
            out.extend_from_slice(frame);
        }
        out
    }

    /// Drains and flattens all queued outbound frames in FIFO order.
    pub fn take_outbound_bytes(&mut self) -> Vec<u8> {
        let total = self.tx_queue.iter().map(Vec::len).sum();
        let mut out = Vec::with_capacity(total);
        for frame in self.tx_queue.drain(..) {
            out.extend_from_slice(&frame);
        }
        out
    }

    /// Feeds incoming compositor bytes through the reassembler, decoder, and state machine.
    ///
    /// Clears the receive buffer fail-closed if any frame fails to decode.
    pub fn ingest_wire_bytes(
        &mut self,
        chunk: &[u8],
    ) -> Result<Vec<WaylandTi3WireEvent>, OsLeafError> {
        self.rx.push_bytes(chunk)?;
        let mut events = Vec::new();
        while let Some(frame) = self.rx.next_frame()? {
            let ev = match decode_wayland_ti3_frame(&frame) {
                Ok(ev) => ev,
                Err(err) => {
                    self.rx.clear();
                    return Err(err);
                }
            };
            let _ = self.state.apply_wire_event(&ev);
            events.push(ev);
        }
        Ok(events)
    }
}

impl OsImeLeaf for WaylandTi3ClientSession {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.state.set_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.state.enabled()
    }

    fn preedit(&self) -> &str {
        self.state.preedit()
    }

    fn committed(&self) -> &str {
        self.state.committed()
    }

    fn buffer_rev(&self) -> u64 {
        self.state.buffer_rev()
    }

    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        self.state.caret_rect(cell_w, cell_h)
    }
}

/// Safe `std::os::unix::net::UnixStream` transport wrapping [`WaylandTi3ClientSession`].
#[cfg(unix)]
pub struct WaylandTi3UnixTransport {
    pub(super) stream: std::os::unix::net::UnixStream,
    pub(super) session: WaylandTi3ClientSession,
}

#[cfg(unix)]
impl WaylandTi3UnixTransport {
    pub(super) const DEFAULT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

    /// Validates `socket_path`, initializes the client session, and connects to the Unix socket.
    pub fn connect_path(
        socket_path: &str,
        object_id: u32,
        enabled: bool,
        initial_serial: u32,
    ) -> Result<Self, OsLeafError> {
        let validated = resolve_wayland_socket_path(None, Some(socket_path))?;
        let session = WaylandTi3ClientSession::new(object_id, enabled, initial_serial)?;
        let stream = std::os::unix::net::UnixStream::connect(&validated)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        stream
            .set_read_timeout(Some(Self::DEFAULT_TIMEOUT))
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        stream
            .set_write_timeout(Some(Self::DEFAULT_TIMEOUT))
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        Ok(Self { stream, session })
    }

    /// Resolves the socket path from Wayland environment variables and connects.
    pub fn connect_env(
        xdg_runtime_dir: Option<&str>,
        wayland_display: Option<&str>,
        object_id: u32,
        enabled: bool,
        initial_serial: u32,
    ) -> Result<Self, OsLeafError> {
        let path = resolve_wayland_socket_path(xdg_runtime_dir, wayland_display)?;
        Self::connect_path(&path, object_id, enabled, initial_serial)
    }

    /// Updates both read and write socket timeouts.
    pub fn set_timeouts(
        &mut self,
        timeout: Option<std::time::Duration>,
    ) -> Result<(), OsLeafError> {
        self.stream
            .set_read_timeout(timeout)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        self.stream
            .set_write_timeout(timeout)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        Ok(())
    }

    /// Returns an immutable reference to the underlying [`WaylandTi3ClientSession`].
    #[must_use]
    pub const fn session(&self) -> &WaylandTi3ClientSession {
        &self.session
    }

    /// Returns a mutable reference to the underlying [`WaylandTi3ClientSession`].
    pub fn session_mut(&mut self) -> &mut WaylandTi3ClientSession {
        &mut self.session
    }

    /// Writes all queued outbound frames to the socket, draining only on full write success.
    pub fn flush_outbound(&mut self) -> Result<usize, OsLeafError> {
        use std::io::Write;

        let bytes = self.session.peek_outbound_bytes();
        if bytes.is_empty() {
            return Ok(0);
        }
        self.stream
            .write_all(&bytes)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        let _ = self.session.take_outbound_bytes();
        Ok(bytes.len())
    }

    /// Reads one chunk from the Unix socket and feeds it into the session state machine.
    pub fn poll_once(&mut self) -> Result<Vec<WaylandTi3WireEvent>, OsLeafError> {
        use std::io::Read;

        let mut buf = [0u8; 4096];
        match self.stream.read(&mut buf) {
            Ok(0) => Err(OsLeafError::Io(std::io::ErrorKind::UnexpectedEof)),
            Ok(n) => self.session.ingest_wire_bytes(&buf[..n]),
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                Ok(Vec::new())
            }
            Err(err) => Err(OsLeafError::Io(err.kind())),
        }
    }
}
