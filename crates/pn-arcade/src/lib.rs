//! Pure-Rust zero-dependency procedural 3D WebGL2 arcade engine for Prangri.

pub mod boot;
pub mod capsule;
pub mod math;
pub mod mesh;
pub mod protocol;
pub mod shaders;

use crate::capsule::{CapsuleGame, GameKind};
use crate::math::TICK_US;
use crate::mesh::{MeshData, build_all_meshes};
use crate::protocol::{
    ARCADE_ABI_VERSION, ARCADE_MAGIC, ArcadeHeader, CMD_BUF_CAP, CmdOp, HEADER_SIZE, INPUT_BUF_LEN,
    InputState, MAX_AUDIO_EVENTS, OPT_RESTART, RC_INVALID_GAME, RC_OK, RC_OVERFLOW, push_u32,
};
use crate::shaders::{FS_SRC, VS_SRC};

/// Top-level standalone engine owned by `pn-arcade-sys`.
pub struct ArcadeEngine {
    width: u32,
    height: u32,
    accum_us: u32,
    dirty_gpu: bool,
    game: CapsuleGame,
    meshes: Vec<MeshData>,
    input_buf: [u8; INPUT_BUF_LEN],
    cmd_buf: Vec<u8>,
    audio_events: Vec<u8>,
}

impl ArcadeEngine {
    /// Initialize the engine for a supported `game_id`.
    pub fn new(
        game_id: u32,
        utc_day: u32,
        width: u32,
        height: u32,
        flags: u32,
    ) -> Result<Self, u32> {
        let Some(kind) = GameKind::from_id(game_id) else {
            return Err(RC_INVALID_GAME);
        };
        Ok(Self {
            width: width.max(1),
            height: height.max(1),
            accum_us: 0,
            dirty_gpu: true,
            game: CapsuleGame::new_for(kind, utc_day, flags as u8),
            meshes: build_all_meshes(),
            input_buf: [0u8; INPUT_BUF_LEN],
            cmd_buf: Vec::with_capacity(32 * 1024),
            audio_events: Vec::with_capacity(MAX_AUDIO_EVENTS),
        })
    }

    /// Update viewport dimensions and request GPU resource re-upload.
    pub fn resize(&mut self, width: u32, height: u32) -> u32 {
        self.width = width.max(1);
        self.height = height.max(1);
        self.dirty_gpu = true;
        RC_OK
    }

    /// Return mutable pointer to the fixed input buffer.
    pub fn input_ptr(&mut self) -> *mut u8 {
        self.input_buf.as_mut_ptr()
    }

    /// Return const pointer to the command buffer, or null when empty.
    pub fn cmd_ptr(&self) -> *const u8 {
        if self.cmd_buf.is_empty() {
            core::ptr::null()
        } else {
            self.cmd_buf.as_ptr()
        }
    }

    /// Advance fixed 60 Hz simulation accumulator by `dt_us` microseconds.
    pub fn tick(&mut self, dt_us: u32) -> u32 {
        let clamped = dt_us.min(50_000);
        self.accum_us = self.accum_us.saturating_add(clamped);
        let mut step_input = InputState::decode(&self.input_buf);
        let dt_s = (TICK_US as f32) / 1_000_000.0;
        let mut stepped = false;
        while self.accum_us >= TICK_US {
            self.accum_us -= TICK_US;
            self.game.tick(dt_s, step_input, &mut self.audio_events);
            step_input.options &= !OPT_RESTART;
            step_input.lane_click = 255;
            step_input.preset_choice = 255;
            stepped = true;
        }
        if !stepped
            && (step_input.actions != 0
                || step_input.lane_click <= 2
                || step_input.preset_choice <= 2
                || (step_input.options & OPT_RESTART != 0))
        {
            self.game.tick(0.0, step_input, &mut self.audio_events);
        }
        // Clear one-shot inputs from the mailbox so consecutive tick() calls
        // without a fresh host write cannot replay stale actions or restarts.
        self.input_buf[0] = 0;
        self.input_buf[1] = 255;
        self.input_buf[2] = 255;
        self.input_buf[3] &= !OPT_RESTART;
        if self.audio_events.len() > MAX_AUDIO_EVENTS {
            self.audio_events.truncate(MAX_AUDIO_EVENTS);
        }
        RC_OK
    }

    /// Serialize [`ArcadeHeader`], audio cues, draw commands, and HUD JSON.
    pub fn render(&mut self) -> Result<u32, u32> {
        self.cmd_buf.clear();
        self.cmd_buf.resize(HEADER_SIZE, 0);

        let audio_count = self.audio_events.len().min(MAX_AUDIO_EVENTS);
        self.cmd_buf
            .extend_from_slice(&self.audio_events[..audio_count]);
        self.audio_events.clear();

        let cmd_start = self.cmd_buf.len();
        let was_dirty = self.dirty_gpu;
        if was_dirty {
            self.cmd_buf.push(CmdOp::UploadShaders as u8);
            let vs_len = u32::try_from(VS_SRC.len()).map_err(|_| {
                self.cmd_buf.clear();
                RC_OVERFLOW
            })?;
            let fs_len = u32::try_from(FS_SRC.len()).map_err(|_| {
                self.cmd_buf.clear();
                RC_OVERFLOW
            })?;
            push_u32(&mut self.cmd_buf, vs_len);
            push_u32(&mut self.cmd_buf, fs_len);
            self.cmd_buf.extend_from_slice(VS_SRC.as_bytes());
            self.cmd_buf.extend_from_slice(FS_SRC.as_bytes());
            for m in &self.meshes {
                m.encode_upload(&mut self.cmd_buf);
            }
        }

        let aspect = (self.width as f32) / (self.height.max(1) as f32);
        let draw_calls = self.game.emit_draw_commands(&mut self.cmd_buf, aspect);
        let cmd_bytes = self.cmd_buf.len() - cmd_start;

        let hud_offset = self.cmd_buf.len();
        let hud_json = self.game.hud_json();
        self.cmd_buf.extend_from_slice(hud_json.as_bytes());
        let hud_bytes = hud_json.len();

        if self.cmd_buf.len() > CMD_BUF_CAP {
            self.dirty_gpu = was_dirty;
            self.cmd_buf.clear();
            return Err(RC_OVERFLOW);
        }

        let cmd_bytes_u32 = u32::try_from(cmd_bytes).map_err(|_| {
            self.dirty_gpu = was_dirty;
            self.cmd_buf.clear();
            RC_OVERFLOW
        })?;
        let audio_count_u32 = u32::try_from(audio_count).map_err(|_| {
            self.dirty_gpu = was_dirty;
            self.cmd_buf.clear();
            RC_OVERFLOW
        })?;
        let hud_offset_u32 = u32::try_from(hud_offset).map_err(|_| {
            self.dirty_gpu = was_dirty;
            self.cmd_buf.clear();
            RC_OVERFLOW
        })?;
        let hud_bytes_u32 = u32::try_from(hud_bytes).map_err(|_| {
            self.dirty_gpu = was_dirty;
            self.cmd_buf.clear();
            RC_OVERFLOW
        })?;
        let total_len_u32 = u32::try_from(self.cmd_buf.len()).map_err(|_| {
            self.dirty_gpu = was_dirty;
            self.cmd_buf.clear();
            RC_OVERFLOW
        })?;
        self.dirty_gpu = false;

        let header = ArcadeHeader {
            magic: ARCADE_MAGIC,
            abi_version: ARCADE_ABI_VERSION,
            cmd_bytes: cmd_bytes_u32,
            audio_event_count: audio_count_u32,
            hud_offset: hud_offset_u32,
            hud_bytes: hud_bytes_u32,
            flags: self.game.header_flags(),
            draw_calls,
        };
        let words = [
            header.magic,
            header.abi_version,
            header.cmd_bytes,
            header.audio_event_count,
            header.hud_offset,
            header.hud_bytes,
            header.flags,
            header.draw_calls,
        ];
        for (i, w) in words.iter().enumerate() {
            self.cmd_buf[i * 4..(i + 1) * 4].copy_from_slice(&w.to_le_bytes());
        }
        Ok(total_len_u32)
    }
}

#[cfg(test)]
mod tests;
