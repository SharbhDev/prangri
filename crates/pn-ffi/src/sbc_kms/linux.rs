use super::*;
use crate::sys_mmap::mmap;
use core::ffi::{c_int, c_long, c_ulong, c_void};
use core::mem::{offset_of, size_of};
use std::fs::OpenOptions;
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::{AsRawFd, RawFd};
use std::ptr;

mod abi;
mod modeset;

use abi::{
    DRM_IOCTL_DROP_MASTER, DRM_IOCTL_MODE_ADDFB2, DRM_IOCTL_MODE_CREATE_DUMB,
    DRM_IOCTL_MODE_CREATEPROPBLOB, DRM_IOCTL_MODE_DESTROY_DUMB, DRM_IOCTL_MODE_DESTROYPROPBLOB,
    DRM_IOCTL_MODE_GETCONNECTOR, DRM_IOCTL_MODE_GETCRTC, DRM_IOCTL_MODE_GETENCODER,
    DRM_IOCTL_MODE_GETPLANE, DRM_IOCTL_MODE_GETPLANERESOURCES, DRM_IOCTL_MODE_GETPROPERTY,
    DRM_IOCTL_MODE_GETRESOURCES, DRM_IOCTL_MODE_MAP_DUMB, DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
    DRM_IOCTL_MODE_OBJ_SETPROPERTY, DRM_IOCTL_MODE_PAGE_FLIP, DRM_IOCTL_MODE_RMFB,
    DRM_IOCTL_MODE_SETCRTC, DRM_IOCTL_SET_CLIENT_CAP, DRM_IOCTL_SET_MASTER, DrmColorLut,
    DrmModeCardRes, DrmModeCreateBlob, DrmModeCreateDumb, DrmModeCrtc, DrmModeCrtcPageFlip,
    DrmModeDestroyBlob, DrmModeDestroyDumb, DrmModeFbCmd2, DrmModeGetConnector, DrmModeGetEncoder,
    DrmModeGetPlane, DrmModeGetPlaneRes, DrmModeGetProperty, DrmModeMapDumb, DrmModeModeinfo,
    DrmModeObjGetProperties, DrmModeObjSetProperty, DrmSetClientCap, MAP_SHARED, O_CLOEXEC, POLLIN,
    PROT_READ, PROT_WRITE, PollFd, ioctl, iowr, munmap, poll, read,
};
use modeset::{create_dumb, crtc_gamma_lut_prop, crtc_prop_value, pick_output, probe_caps};

fn drm_err(op: &'static str) -> KmsError {
    KmsError::Drm {
        op,
        detail: io::Error::last_os_error().to_string(),
    }
}

fn ioctl_mut<T>(fd: RawFd, req: u64, arg: &mut T, op: &'static str) -> Result<(), KmsError> {
    // SAFETY: `fd` is an open DRM device. `arg` is a live `repr(C)` struct whose
    // layout matches the kernel ioctl identified by `req`.
    let rc = unsafe { ioctl(fd, req as c_ulong, (arg as *mut T).cast()) };
    if rc < 0 { Err(drm_err(op)) } else { Ok(()) }
}

fn ioctl_none(fd: RawFd, req: u64, op: &'static str) -> Result<(), KmsError> {
    // SAFETY: `fd` is an open DRM device and `req` is an argument-less `DRM_IO` ioctl.
    let rc = unsafe { ioctl(fd, req as c_ulong, ptr::null_mut()) };
    if rc < 0 { Err(drm_err(op)) } else { Ok(()) }
}

fn empty_crtc(crtc_id: u32) -> DrmModeCrtc {
    DrmModeCrtc {
        set_connectors_ptr: 0,
        count_connectors: 0,
        crtc_id,
        fb_id: 0,
        x: 0,
        y: 0,
        gamma_size: 0,
        mode_valid: 0,
        mode: DrmModeModeinfo {
            clock: 0,
            hdisplay: 0,
            hsync_start: 0,
            hsync_end: 0,
            htotal: 0,
            hskew: 0,
            vdisplay: 0,
            vsync_start: 0,
            vsync_end: 0,
            vtotal: 0,
            vscan: 0,
            vrefresh: 0,
            flags: 0,
            type_: 0,
            name: [0; DRM_DISPLAY_MODE_LEN],
        },
    }
}

const MAX_DRM_OBJECTS: usize = 1_024;
const MAX_DRM_FORMATS: usize = 256;
const MAX_DRM_PROPS: usize = 256;
const MAX_DRM_MODES: usize = 512;

fn bounded_drm_count(count: u32, max: usize, op: &'static str) -> Result<usize, KmsError> {
    let n = count as usize;
    if n > max {
        return Err(KmsError::Drm {
            op,
            detail: format!("DRM object count {n} exceeds cap {max}"),
        });
    }
    Ok(n)
}

fn open_drm(path: &Path) -> Result<std::fs::File, KmsError> {
    validate_drm_device_path(path)?;
    let meta = std::fs::symlink_metadata(path).map_err(|e| KmsError::DeviceUnavailable {
        path: super::sanitize_drm_path_for_error(path),
        detail: e.to_string(),
    })?;
    if meta.file_type().is_symlink() {
        return Err(KmsError::DeviceUnavailable {
            path: super::sanitize_drm_path_for_error(path),
            detail: "DRM device path must not be a symlink".to_owned(),
        });
    }
    OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(O_CLOEXEC)
        .open(path)
        .map_err(|e| KmsError::DeviceUnavailable {
            path: super::sanitize_drm_path_for_error(path),
            detail: e.to_string(),
        })
}

fn cstr_name(bytes: &[u8]) -> &str {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    core::str::from_utf8(&bytes[..end]).unwrap_or("")
}

fn scale_u16(channel: u8) -> u16 {
    (u16::from(channel) << 8) | u16::from(channel)
}

struct DumbBuf {
    handle: u32,
    fb_id: u32,
    pitch: u32,
    size: usize,
    map: *mut u8,
}

impl DumbBuf {
    fn destroy(&mut self, fd: RawFd) {
        if !self.map.is_null() {
            // SAFETY: `map` came from `mmap` of this dumb buffer and `size` is the mapped length.
            let _ = unsafe { munmap(self.map.cast(), self.size) };
            self.map = ptr::null_mut();
        }
        if self.fb_id != 0 {
            let mut fb = self.fb_id;
            let _ = ioctl_mut(fd, DRM_IOCTL_MODE_RMFB, &mut fb, "rmfb");
            self.fb_id = 0;
        }
        if self.handle != 0 {
            let mut destroy = DrmModeDestroyDumb {
                handle: self.handle,
            };
            let _ = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_DESTROY_DUMB,
                &mut destroy,
                "destroy_dumb",
            );
            self.handle = 0;
        }
    }
}

pub(super) struct LinuxKmsDisplay {
    file: std::fs::File,
    pub caps: PlaneCaps,
    pub format: SbcFormat,
    pub width: u32,
    pub height: u32,
    bpp: u32,
    crtc_id: u32,
    connector_id: u32,
    mode: DrmModeModeinfo,
    bufs: [DumbBuf; 2],
    front: usize,
    gamma_prop: Option<u32>,
    gamma_blob: u32,
    modeset_done: bool,
    saved_crtc: DrmModeCrtc,
    crtc_touched: bool,
    is_master: bool,
    crtc_index: u32,
    flip_stats: FlipStats,
    pending_submit: Option<u32>,
}

impl Drop for LinuxKmsDisplay {
    fn drop(&mut self) {
        // Restore first: it needs DRM master and the CRTC must not scan out a freed buffer.
        let _ = self.restore_crtc();
        let fd = self.file.as_raw_fd();
        if self.gamma_blob != 0 {
            let mut blob = DrmModeDestroyBlob {
                blob_id: self.gamma_blob,
            };
            let _ = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_DESTROYPROPBLOB,
                &mut blob,
                "destroy_blob",
            );
            self.gamma_blob = 0;
        }
        self.bufs[0].destroy(fd);
        self.bufs[1].destroy(fd);
        let _ = self.drop_master();
    }
}

/// Reads one batch of DRM events and returns the sequence of each flip-complete event.
fn read_drm_events(fd: RawFd) -> Result<Vec<u32>, KmsError> {
    let mut buf = [0u8; MAX_DRM_EVENT_READ_BYTES];
    // SAFETY: `buf` is a writable stack array of `buf.len()` bytes.
    let n = unsafe { read(fd, buf.as_mut_ptr().cast(), buf.len()) };
    if n < 0 {
        return Err(drm_err("read_event"));
    }
    parse_drm_flip_sequences(&buf[..n as usize])
}

#[repr(C)]
struct DrmWaitVblank {
    kind: u32,
    sequence: u32,
    tval_sec: c_long,
    tval_usec: c_long,
}

const DRM_VBLANK_RELATIVE: u32 = 0x1;
const DRM_IOCTL_WAIT_VBLANK: u64 = iowr(0x3a, size_of::<DrmWaitVblank>());

/// Reads the current vblank counter of CRTC `index` without waiting.
fn current_vblank(fd: RawFd, index: u32) -> Result<u32, KmsError> {
    let bits = vblank_crtc_bits(index).ok_or_else(|| KmsError::Drm {
        op: "wait_vblank",
        detail: format!("CRTC index {index} exceeds 31"),
    })?;
    let mut req = DrmWaitVblank {
        kind: DRM_VBLANK_RELATIVE | bits,
        sequence: 0,
        tval_sec: 0,
        tval_usec: 0,
    };
    ioctl_mut(fd, DRM_IOCTL_WAIT_VBLANK, &mut req, "wait_vblank")?;
    Ok(req.sequence)
}

#[repr(C)]
struct DrmModeGetBlob {
    blob_id: u32,
    length: u32,
    data: u64,
}

const DRM_IOCTL_MODE_GETPROPBLOB: u64 = iowr(0xac, size_of::<DrmModeGetBlob>());

/// Blocks for the flip of the bounded `--frames` mode. The run mode never calls it.
fn wait_flip(fd: RawFd) -> Result<Vec<u32>, KmsError> {
    let mut pfd = PollFd {
        fd,
        events: POLLIN,
        revents: 0,
    };
    // SAFETY: `pfd` is a live poll descriptor for the DRM fd.
    let rc = unsafe { poll(&mut pfd, 1, 1_000) };
    if rc <= 0 || (pfd.revents & POLLIN) == 0 {
        return Err(KmsError::Drm {
            op: "page_flip_wait",
            detail: "timed out waiting for DRM flip event".to_owned(),
        });
    }
    let seqs = read_drm_events(fd)?;
    if seqs.is_empty() {
        return Err(KmsError::Drm {
            op: "read_event",
            detail: "DRM event read held no flip-complete event".to_owned(),
        });
    }
    Ok(seqs)
}

pub(super) fn probe_drm(path: &Path) -> Result<DrmProbe, KmsError> {
    let file = open_drm(path)?;
    let fd = file.as_raw_fd();
    let caps = probe_caps(fd)?;
    let selected = if sbc_select_format(caps) == SbcFormat::C8 as u32 {
        SbcFormat::C8
    } else {
        SbcFormat::Rgb565
    };
    let (_conn, _crtc, mode, _index) =
        pick_output(fd, 0, 0).or_else(|_| pick_output(fd, 1280, 720))?;
    Ok(DrmProbe {
        device: path.display().to_string(),
        caps,
        selected_format: selected,
        connector_width: u32::from(mode.hdisplay),
        connector_height: u32::from(mode.vdisplay),
    })
}

impl LinuxKmsDisplay {
    pub(super) fn open(
        width: u32,
        height: u32,
        path: &Path,
        forced: Option<SbcFormat>,
    ) -> Result<Self, KmsError> {
        let file = open_drm(path)?;
        let fd = file.as_raw_fd();
        // Take master explicitly. Closing `file` on any later error releases it.
        ioctl_none(fd, DRM_IOCTL_SET_MASTER, "set_master")?;
        let caps = probe_caps(fd)?;
        let probed = if sbc_select_format(caps) == SbcFormat::C8 as u32 {
            SbcFormat::C8
        } else {
            SbcFormat::Rgb565
        };
        let format = match forced {
            Some(SbcFormat::Rgb565) => SbcFormat::Rgb565,
            Some(SbcFormat::C8) if probed == SbcFormat::C8 => SbcFormat::C8,
            Some(SbcFormat::C8) => {
                return Err(KmsError::Drm {
                    op: "select_format",
                    detail: "C8 scanout requires DRM_FORMAT_C8 and GAMMA_LUT".to_owned(),
                });
            }
            Some(SbcFormat::Unknown) | None => probed,
        };
        let (connector_id, crtc_id, mode, crtc_index) = pick_output(fd, width, height)?;
        let mut saved_crtc = empty_crtc(crtc_id);
        ioctl_mut(fd, DRM_IOCTL_MODE_GETCRTC, &mut saved_crtc, "get_crtc")?;
        saved_crtc.set_connectors_ptr = 0;
        saved_crtc.count_connectors = 0;
        let scan_w = u32::from(mode.hdisplay);
        let scan_h = u32::from(mode.vdisplay);
        if scan_w == 0 || scan_h == 0 || scan_w > 1920 || scan_h > 1080 {
            return Err(KmsError::Drm {
                op: "pick_output",
                detail: format!("connector mode {scan_w}x{scan_h} exceeds the 1080p cap"),
            });
        }
        let (bpp, fourcc) = match format {
            SbcFormat::C8 => (8, DRM_FORMAT_C8),
            SbcFormat::Rgb565 | SbcFormat::Unknown => (16, DRM_FORMAT_RGB565),
        };
        let buf0 = create_dumb(fd, scan_w, scan_h, bpp, fourcc)?;
        let buf1 = match create_dumb(fd, scan_w, scan_h, bpp, fourcc) {
            Ok(buf) => buf,
            Err(err) => {
                let mut first = buf0;
                first.destroy(fd);
                return Err(err);
            }
        };
        let gamma_prop = if format == SbcFormat::C8 {
            crtc_gamma_lut_prop(fd, crtc_id)?
        } else {
            None
        };
        Ok(Self {
            file,
            caps,
            format,
            width: scan_w,
            height: scan_h,
            bpp,
            crtc_id,
            connector_id,
            mode,
            bufs: [buf0, buf1],
            front: 0,
            gamma_prop,
            gamma_blob: 0,
            modeset_done: false,
            saved_crtc,
            crtc_touched: false,
            is_master: true,
            crtc_index,
            flip_stats: FlipStats::default(),
            pending_submit: None,
        })
    }

    pub(super) fn set_master(&mut self) -> Result<(), KmsError> {
        ioctl_none(self.file.as_raw_fd(), DRM_IOCTL_SET_MASTER, "set_master")?;
        self.is_master = true;
        Ok(())
    }

    pub(super) fn drop_master(&mut self) -> Result<(), KmsError> {
        if !self.is_master {
            return Ok(());
        }
        self.is_master = false;
        ioctl_none(self.file.as_raw_fd(), DRM_IOCTL_DROP_MASTER, "drop_master")
    }

    pub(super) fn force_modeset(&mut self) {
        self.modeset_done = false;
    }

    /// Puts back the CRTC state saved at open and clears the programmed `GAMMA_LUT`.
    pub(super) fn restore_crtc(&mut self) -> Result<(), KmsError> {
        if !self.crtc_touched || !self.is_master {
            return Ok(());
        }
        self.crtc_touched = false;
        self.modeset_done = false;
        let fd = self.file.as_raw_fd();
        if let (Some(prop_id), true) = (self.gamma_prop, self.gamma_blob != 0) {
            let mut reset = DrmModeObjSetProperty {
                value: 0,
                prop_id,
                obj_id: self.crtc_id,
                obj_type: DRM_MODE_OBJECT_CRTC,
                pad: 0,
            };
            let _ = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_OBJ_SETPROPERTY,
                &mut reset,
                "reset_gamma_lut",
            );
        }
        let mut crtc = self.saved_crtc;
        if crtc.fb_id != 0 && crtc.mode_valid != 0 {
            crtc.set_connectors_ptr = (&self.connector_id as *const u32) as u64;
            crtc.count_connectors = 1;
        } else {
            crtc = empty_crtc(self.crtc_id);
        }
        ioctl_mut(fd, DRM_IOCTL_MODE_SETCRTC, &mut crtc, "restore_crtc")
    }

    fn program_gamma(&mut self, palette: &C8Palette) -> Result<(), KmsError> {
        let Some(prop_id) = self.gamma_prop else {
            return Err(KmsError::MissingPalette);
        };
        let fd = self.file.as_raw_fd();
        let mut lut = [DrmColorLut {
            red: 0,
            green: 0,
            blue: 0,
            reserved: 0,
        }; GAMMA_LUT_ENTRIES];
        for (idx, slot) in lut.iter_mut().enumerate() {
            let argb = palette.get(idx as u8).unwrap_or(0);
            let (r, g, b) = argb_to_rgb(argb);
            slot.red = scale_u16(r);
            slot.green = scale_u16(g);
            slot.blue = scale_u16(b);
        }
        if self.gamma_blob != 0 {
            let mut destroy = DrmModeDestroyBlob {
                blob_id: self.gamma_blob,
            };
            let _ = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_DESTROYPROPBLOB,
                &mut destroy,
                "destroy_blob",
            );
            self.gamma_blob = 0;
        }
        let mut blob = DrmModeCreateBlob {
            data: lut.as_ptr() as u64,
            length: (size_of::<DrmColorLut>() * GAMMA_LUT_ENTRIES) as u32,
            blob_id: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_CREATEPROPBLOB, &mut blob, "create_blob")?;
        let mut set = DrmModeObjSetProperty {
            value: u64::from(blob.blob_id),
            prop_id,
            obj_id: self.crtc_id,
            obj_type: DRM_MODE_OBJECT_CRTC,
            pad: 0,
        };
        if let Err(err) = ioctl_mut(
            fd,
            DRM_IOCTL_MODE_OBJ_SETPROPERTY,
            &mut set,
            "set_gamma_lut",
        ) {
            let mut destroy = DrmModeDestroyBlob {
                blob_id: blob.blob_id,
            };
            let _ = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_DESTROYPROPBLOB,
                &mut destroy,
                "destroy_blob",
            );
            return Err(err);
        }
        self.gamma_blob = blob.blob_id;
        Ok(())
    }

    pub(super) fn present(
        &mut self,
        src: &[u8],
        src_stride: u32,
        palette: Option<&C8Palette>,
    ) -> Result<(), KmsError> {
        if self.present_async(src, src_stride, palette)? == PresentKind::FlipQueued {
            let seqs = wait_flip(self.file.as_raw_fd())?;
            self.flip_stats.record(self.pending_submit.take(), &seqs);
        }
        Ok(())
    }

    pub(super) fn raw_fd(&self) -> RawFd {
        self.file.as_raw_fd()
    }

    pub(super) fn handle_drm_events(&mut self) -> Result<u32, KmsError> {
        let seqs = read_drm_events(self.file.as_raw_fd())?;
        self.flip_stats.record(self.pending_submit.take(), &seqs);
        Ok(u32::try_from(seqs.len()).unwrap_or(u32::MAX))
    }

    pub(super) fn flip_stats(&self) -> FlipStats {
        self.flip_stats
    }

    pub(super) fn program_palette(&mut self, palette: &C8Palette) -> Result<(), KmsError> {
        self.program_gamma(palette)
    }

    pub(super) fn read_gamma_lut(&self) -> Result<Vec<[u8; 3]>, KmsError> {
        let fd = self.file.as_raw_fd();
        let Some(prop_id) = self.gamma_prop else {
            return Err(KmsError::MissingPalette);
        };
        let blob_id = crtc_prop_value(fd, self.crtc_id, prop_id)?;
        let blob_id = u32::try_from(blob_id)
            .ok()
            .filter(|b| *b != 0)
            .ok_or_else(|| KmsError::Drm {
                op: "get_blob",
                detail: "CRTC holds no GAMMA_LUT blob".to_owned(),
            })?;
        let mut blob = DrmModeGetBlob {
            blob_id,
            length: 0,
            data: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETPROPBLOB, &mut blob, "get_blob")?;
        let len = bounded_drm_count(blob.length, 4_096 * 8, "get_blob")?;
        let mut bytes = vec![0u8; len];
        blob.data = bytes.as_mut_ptr() as u64;
        ioctl_mut(fd, DRM_IOCTL_MODE_GETPROPBLOB, &mut blob, "get_blob")?;
        bytes.truncate((blob.length as usize).min(len));
        parse_gamma_lut_blob(&bytes)
    }

    pub(super) fn present_async(
        &mut self,
        src: &[u8],
        src_stride: u32,
        palette: Option<&C8Palette>,
    ) -> Result<PresentKind, KmsError> {
        let bpp_bytes = (self.bpp / 8) as usize;
        let row_bytes = (self.width as usize)
            .checked_mul(bpp_bytes)
            .ok_or_else(|| KmsError::Drm {
                op: "present",
                detail: "row byte size overflows usize".to_owned(),
            })?;
        let expected = (src_stride as usize)
            .checked_mul(self.height as usize)
            .ok_or_else(|| KmsError::Drm {
                op: "present",
                detail: "source buffer size overflows usize".to_owned(),
            })?;
        if src.len() < expected || (src_stride as usize) < row_bytes {
            return Err(KmsError::BufferSize {
                expected,
                got: src.len(),
            });
        }
        if self.format == SbcFormat::C8 {
            let pal = palette.ok_or(KmsError::MissingPalette)?;
            self.program_gamma(pal)?;
        }
        let back = 1 - self.front;
        let pitch = self.bufs[back].pitch as usize;
        let map = self.bufs[back].map;
        let buf_size = self.bufs[back].size;
        let dst_needed = pitch.checked_mul(self.height as usize);
        if map.is_null() {
            return Err(KmsError::Drm {
                op: "present",
                detail: "dumb buffer is unmapped".to_owned(),
            });
        }
        if pitch < row_bytes || dst_needed.is_none_or(|n| n > buf_size) {
            return Err(KmsError::Drm {
                op: "present",
                detail: "dumb buffer mapping is smaller than frame geometry".to_owned(),
            });
        }
        for y in 0..self.height as usize {
            let src_off = y * (src_stride as usize);
            let dst_off = y * pitch;
            // SAFETY: `map` is a live writable mapping of `buf_size` bytes.
            // Both `src_off + row_bytes <= src.len()` and `dst_off + row_bytes <= buf_size`
            // are verified above.
            unsafe {
                ptr::copy_nonoverlapping(src.as_ptr().add(src_off), map.add(dst_off), row_bytes);
            }
        }
        let fd = self.file.as_raw_fd();
        let fb_id = self.bufs[back].fb_id;
        if !self.modeset_done {
            let mut crtc = DrmModeCrtc {
                set_connectors_ptr: (&self.connector_id as *const u32) as u64,
                count_connectors: 1,
                crtc_id: self.crtc_id,
                fb_id,
                x: 0,
                y: 0,
                gamma_size: 0,
                mode_valid: 1,
                mode: self.mode,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_SETCRTC, &mut crtc, "setcrtc")?;
            self.modeset_done = true;
            self.crtc_touched = true;
            self.front = back;
            Ok(PresentKind::Modeset)
        } else {
            let mut flip = DrmModeCrtcPageFlip {
                crtc_id: self.crtc_id,
                fb_id,
                flags: DRM_MODE_PAGE_FLIP_EVENT,
                reserved: 0,
                user_data: 0,
            };
            let submit = current_vblank(fd, self.crtc_index)?;
            ioctl_mut(fd, DRM_IOCTL_MODE_PAGE_FLIP, &mut flip, "page_flip")?;
            self.pending_submit = Some(submit);
            self.front = back;
            Ok(PresentKind::FlipQueued)
        }
    }
}
