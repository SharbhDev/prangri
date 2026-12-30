//! DRM ioctl numbers, UAPI structs, and libc declarations.

use super::*;

pub(super) const O_CLOEXEC: i32 = 0o2000000;

pub(super) const PROT_READ: i32 = 1;

pub(super) const PROT_WRITE: i32 = 2;

pub(super) const MAP_SHARED: i32 = 1;

pub(super) const POLLIN: i16 = 0x0001;

pub(super) const fn iowr(nr: u8, size: usize) -> u64 {
    (3u64 << 30) | ((size as u64) << 16) | (0x64u64 << 8) | (nr as u64)
}

pub(super) const fn io(nr: u8) -> u64 {
    (0x64u64 << 8) | (nr as u64)
}

pub(super) const DRM_IOCTL_SET_CLIENT_CAP: u64 = iowr(0x0d, size_of::<DrmSetClientCap>());

pub(super) const DRM_IOCTL_SET_MASTER: u64 = io(0x1e);

pub(super) const DRM_IOCTL_DROP_MASTER: u64 = io(0x1f);

pub(super) const DRM_IOCTL_MODE_GETCRTC: u64 = iowr(0xa1, size_of::<DrmModeCrtc>());

pub(super) const DRM_IOCTL_MODE_GETRESOURCES: u64 = iowr(0xa0, size_of::<DrmModeCardRes>());

pub(super) const DRM_IOCTL_MODE_SETCRTC: u64 = iowr(0xa2, size_of::<DrmModeCrtc>());

pub(super) const DRM_IOCTL_MODE_GETENCODER: u64 = iowr(0xa6, size_of::<DrmModeGetEncoder>());

pub(super) const DRM_IOCTL_MODE_GETCONNECTOR: u64 = iowr(0xa7, size_of::<DrmModeGetConnector>());

pub(super) const DRM_IOCTL_MODE_GETPROPERTY: u64 = iowr(0xaa, size_of::<DrmModeGetProperty>());

pub(super) const DRM_IOCTL_MODE_RMFB: u64 = iowr(0xaf, size_of::<u32>());

pub(super) const DRM_IOCTL_MODE_PAGE_FLIP: u64 = iowr(0xb0, size_of::<DrmModeCrtcPageFlip>());

pub(super) const DRM_IOCTL_MODE_CREATE_DUMB: u64 = iowr(0xb2, size_of::<DrmModeCreateDumb>());

pub(super) const DRM_IOCTL_MODE_MAP_DUMB: u64 = iowr(0xb3, size_of::<DrmModeMapDumb>());

pub(super) const DRM_IOCTL_MODE_DESTROY_DUMB: u64 = iowr(0xb4, size_of::<DrmModeDestroyDumb>());

pub(super) const DRM_IOCTL_MODE_GETPLANERESOURCES: u64 =
    iowr(0xb5, size_of::<DrmModeGetPlaneRes>());

pub(super) const DRM_IOCTL_MODE_GETPLANE: u64 = iowr(0xb6, size_of::<DrmModeGetPlane>());

pub(super) const DRM_IOCTL_MODE_ADDFB2: u64 = iowr(0xb8, size_of::<DrmModeFbCmd2>());

pub(super) const DRM_IOCTL_MODE_OBJ_GETPROPERTIES: u64 =
    iowr(0xb9, size_of::<DrmModeObjGetProperties>());

pub(super) const DRM_IOCTL_MODE_OBJ_SETPROPERTY: u64 =
    iowr(0xba, size_of::<DrmModeObjSetProperty>());

pub(super) const DRM_IOCTL_MODE_CREATEPROPBLOB: u64 = iowr(0xbd, size_of::<DrmModeCreateBlob>());

pub(super) const DRM_IOCTL_MODE_DESTROYPROPBLOB: u64 = iowr(0xbe, size_of::<DrmModeDestroyBlob>());

const _: () = {
    assert!(DRM_IOCTL_SET_MASTER == 0x641e);
    assert!(DRM_IOCTL_DROP_MASTER == 0x641f);
    assert!(DRM_IOCTL_MODE_GETCRTC == 0xc068_64a1);
};

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmSetClientCap {
    pub(super) capability: u64,
    pub(super) value: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeCardRes {
    pub(super) fb_id_ptr: u64,
    pub(super) crtc_id_ptr: u64,
    pub(super) connector_id_ptr: u64,
    pub(super) encoder_id_ptr: u64,
    pub(super) count_fbs: u32,
    pub(super) count_crtcs: u32,
    pub(super) count_connectors: u32,
    pub(super) count_encoders: u32,
    pub(super) min_width: u32,
    pub(super) max_width: u32,
    pub(super) min_height: u32,
    pub(super) max_height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeModeinfo {
    pub(super) clock: u32,
    pub(super) hdisplay: u16,
    pub(super) hsync_start: u16,
    pub(super) hsync_end: u16,
    pub(super) htotal: u16,
    pub(super) hskew: u16,
    pub(super) vdisplay: u16,
    pub(super) vsync_start: u16,
    pub(super) vsync_end: u16,
    pub(super) vtotal: u16,
    pub(super) vscan: u16,
    pub(super) vrefresh: u32,
    pub(super) flags: u32,
    pub(super) type_: u32,
    pub(super) name: [u8; DRM_DISPLAY_MODE_LEN],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeCrtc {
    pub(super) set_connectors_ptr: u64,
    pub(super) count_connectors: u32,
    pub(super) crtc_id: u32,
    pub(super) fb_id: u32,
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) gamma_size: u32,
    pub(super) mode_valid: u32,
    pub(super) mode: DrmModeModeinfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeGetEncoder {
    pub(super) encoder_id: u32,
    pub(super) encoder_type: u32,
    pub(super) crtc_id: u32,
    pub(super) possible_crtcs: u32,
    pub(super) possible_clones: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeGetConnector {
    pub(super) encoders_ptr: u64,
    pub(super) modes_ptr: u64,
    pub(super) props_ptr: u64,
    pub(super) prop_values_ptr: u64,
    pub(super) count_modes: u32,
    pub(super) count_props: u32,
    pub(super) count_encoders: u32,
    pub(super) encoder_id: u32,
    pub(super) connector_id: u32,
    pub(super) connector_type: u32,
    pub(super) connector_type_id: u32,
    pub(super) connection: u32,
    pub(super) mm_width: u32,
    pub(super) mm_height: u32,
    pub(super) subpixel: u32,
    pub(super) pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeGetPlaneRes {
    pub(super) plane_id_ptr: u64,
    pub(super) count_planes: u32,
    pub(super) pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeGetPlane {
    pub(super) plane_id: u32,
    pub(super) crtc_id: u32,
    pub(super) fb_id: u32,
    pub(super) possible_crtcs: u32,
    pub(super) gamma_size: u32,
    pub(super) count_format_types: u32,
    pub(super) format_type_ptr: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeGetProperty {
    pub(super) values_ptr: u64,
    pub(super) enum_blob_ptr: u64,
    pub(super) prop_id: u32,
    pub(super) flags: u32,
    pub(super) name: [u8; DRM_PROP_NAME_LEN],
    pub(super) count_values: u32,
    pub(super) count_enum_blobs: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeObjGetProperties {
    pub(super) props_ptr: u64,
    pub(super) prop_values_ptr: u64,
    pub(super) count_props: u32,
    pub(super) obj_id: u32,
    pub(super) obj_type: u32,
    pub(super) pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeObjSetProperty {
    pub(super) value: u64,
    pub(super) prop_id: u32,
    pub(super) obj_id: u32,
    pub(super) obj_type: u32,
    pub(super) pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeCreateDumb {
    pub(super) height: u32,
    pub(super) width: u32,
    pub(super) bpp: u32,
    pub(super) flags: u32,
    pub(super) handle: u32,
    pub(super) pitch: u32,
    pub(super) size: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeMapDumb {
    pub(super) handle: u32,
    pub(super) pad: u32,
    pub(super) offset: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeDestroyDumb {
    pub(super) handle: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeFbCmd2 {
    pub(super) fb_id: u32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) pixel_format: u32,
    pub(super) flags: u32,
    pub(super) handles: [u32; 4],
    pub(super) pitches: [u32; 4],
    pub(super) offsets: [u32; 4],
    pub(super) modifier: [u64; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeCrtcPageFlip {
    pub(super) crtc_id: u32,
    pub(super) fb_id: u32,
    pub(super) flags: u32,
    pub(super) reserved: u32,
    pub(super) user_data: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeCreateBlob {
    pub(super) data: u64,
    pub(super) length: u32,
    pub(super) blob_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmModeDestroyBlob {
    pub(super) blob_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DrmColorLut {
    pub(super) red: u16,
    pub(super) green: u16,
    pub(super) blue: u16,
    pub(super) reserved: u16,
}

#[repr(C)]
pub(super) struct PollFd {
    pub(super) fd: i32,
    pub(super) events: i16,
    pub(super) revents: i16,
}

const _: () = {
    assert!(size_of::<DrmWaitVblank>() == 8 + 2 * size_of::<c_long>());
    assert!(size_of::<DrmModeGetBlob>() == 16);
    assert!(size_of::<DrmSetClientCap>() == 16);
    assert!(size_of::<DrmModeCardRes>() == 64);
    assert!(size_of::<DrmModeModeinfo>() == 68);
    assert!(size_of::<DrmModeCrtc>() == 104);
    assert!(size_of::<DrmModeGetEncoder>() == 20);
    assert!(size_of::<DrmModeGetConnector>() == 80);
    assert!(size_of::<DrmModeGetPlaneRes>() == 16);
    assert!(size_of::<DrmModeGetPlane>() == 32);
    assert!(size_of::<DrmModeGetProperty>() == 64);
    assert!(size_of::<DrmModeObjGetProperties>() == 32);
    assert!(offset_of!(DrmModeObjGetProperties, obj_type) == 24);
    assert!(size_of::<DrmModeObjSetProperty>() == 24);
    assert!(size_of::<DrmModeCreateDumb>() == 32);
    assert!(size_of::<DrmModeMapDumb>() == 16);
    assert!(size_of::<DrmModeDestroyDumb>() == 4);
    assert!(size_of::<DrmModeFbCmd2>() == 104);
    assert!(offset_of!(DrmModeFbCmd2, modifier) == 72);
    assert!(size_of::<DrmModeCrtcPageFlip>() == 24);
    assert!(size_of::<DrmModeCreateBlob>() == 16);
    assert!(size_of::<DrmColorLut>() == 8);
};

unsafe extern "C" {
    pub(super) fn ioctl(fd: c_int, request: c_ulong, arg: *mut c_void) -> c_int;
    pub(super) fn munmap(addr: *mut c_void, len: usize) -> i32;
    pub(super) fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: i32) -> i32;
    pub(super) fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;
}
