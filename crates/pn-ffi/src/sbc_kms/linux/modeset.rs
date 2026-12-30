//! Capability probe, output selection, and dumb buffers.

use super::*;

pub(super) fn probe_caps(fd: RawFd) -> Result<PlaneCaps, KmsError> {
    let mut cap = DrmSetClientCap {
        capability: DRM_CLIENT_CAP_UNIVERSAL_PLANES,
        value: 1,
    };
    let _ = ioctl_mut(fd, DRM_IOCTL_SET_CLIENT_CAP, &mut cap, "set_client_cap");

    let mut plane_res = DrmModeGetPlaneRes {
        plane_id_ptr: 0,
        count_planes: 0,
        pad: 0,
    };
    ioctl_mut(
        fd,
        DRM_IOCTL_MODE_GETPLANERESOURCES,
        &mut plane_res,
        "get_plane_resources",
    )?;
    let plane_count = bounded_drm_count(
        plane_res.count_planes,
        MAX_DRM_OBJECTS,
        "get_plane_resources",
    )?;
    let mut plane_ids = vec![0u32; plane_count];
    if !plane_ids.is_empty() {
        plane_res.plane_id_ptr = plane_ids.as_mut_ptr() as u64;
        ioctl_mut(
            fd,
            DRM_IOCTL_MODE_GETPLANERESOURCES,
            &mut plane_res,
            "get_plane_resources",
        )?;
        let got = (plane_res.count_planes as usize).min(plane_ids.len());
        plane_ids.truncate(got);
    }
    let mut has_c8 = false;
    for plane_id in plane_ids {
        let mut plane = DrmModeGetPlane {
            plane_id,
            crtc_id: 0,
            fb_id: 0,
            possible_crtcs: 0,
            gamma_size: 0,
            count_format_types: 0,
            format_type_ptr: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETPLANE, &mut plane, "get_plane")?;
        let fmt_count = bounded_drm_count(plane.count_format_types, MAX_DRM_FORMATS, "get_plane")?;
        let mut formats = vec![0u32; fmt_count];
        if !formats.is_empty() {
            plane.format_type_ptr = formats.as_mut_ptr() as u64;
            ioctl_mut(fd, DRM_IOCTL_MODE_GETPLANE, &mut plane, "get_plane")?;
            let got = (plane.count_format_types as usize).min(formats.len());
            formats.truncate(got);
        }
        if formats.contains(&DRM_FORMAT_C8) {
            has_c8 = true;
        }
    }

    let mut res = DrmModeCardRes {
        fb_id_ptr: 0,
        crtc_id_ptr: 0,
        connector_id_ptr: 0,
        encoder_id_ptr: 0,
        count_fbs: 0,
        count_crtcs: 0,
        count_connectors: 0,
        count_encoders: 0,
        min_width: 0,
        max_width: 0,
        min_height: 0,
        max_height: 0,
    };
    ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
    let crtc_count = bounded_drm_count(res.count_crtcs, MAX_DRM_OBJECTS, "get_resources")?;
    let conn_count = bounded_drm_count(res.count_connectors, MAX_DRM_OBJECTS, "get_resources")?;
    let enc_count = bounded_drm_count(res.count_encoders, MAX_DRM_OBJECTS, "get_resources")?;
    let fb_count = bounded_drm_count(res.count_fbs, MAX_DRM_OBJECTS, "get_resources")?;
    let mut crtcs = vec![0u32; crtc_count];
    res.crtc_id_ptr = if crtcs.is_empty() {
        0
    } else {
        crtcs.as_mut_ptr() as u64
    };
    let mut connectors = vec![0u32; conn_count];
    res.connector_id_ptr = if connectors.is_empty() {
        0
    } else {
        connectors.as_mut_ptr() as u64
    };
    let mut encoders = vec![0u32; enc_count];
    res.encoder_id_ptr = if encoders.is_empty() {
        0
    } else {
        encoders.as_mut_ptr() as u64
    };
    let mut fbs = vec![0u32; fb_count];
    res.fb_id_ptr = if fbs.is_empty() {
        0
    } else {
        fbs.as_mut_ptr() as u64
    };
    ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
    let got_crtcs = (res.count_crtcs as usize).min(crtcs.len());
    crtcs.truncate(got_crtcs);

    let mut has_gamma = false;
    for crtc_id in crtcs {
        if crtc_gamma_lut_prop(fd, crtc_id)?.is_some() {
            has_gamma = true;
            break;
        }
    }
    Ok(PlaneCaps::new(has_c8, has_gamma))
}

/// Returns the current value of property `prop_id` on CRTC `crtc_id`.
pub(super) fn crtc_prop_value(fd: RawFd, crtc_id: u32, prop_id: u32) -> Result<u64, KmsError> {
    let mut props = DrmModeObjGetProperties {
        props_ptr: 0,
        prop_values_ptr: 0,
        count_props: 0,
        obj_id: crtc_id,
        obj_type: DRM_MODE_OBJECT_CRTC,
        pad: 0,
    };
    ioctl_mut(
        fd,
        DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
        &mut props,
        "obj_get_properties",
    )?;
    let count = bounded_drm_count(props.count_props, MAX_DRM_PROPS, "obj_get_properties")?;
    let mut ids = vec![0u32; count];
    let mut values = vec![0u64; count];
    if !ids.is_empty() {
        props.props_ptr = ids.as_mut_ptr() as u64;
        props.prop_values_ptr = values.as_mut_ptr() as u64;
        ioctl_mut(
            fd,
            DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
            &mut props,
            "obj_get_properties",
        )?;
    }
    let got = (props.count_props as usize).min(ids.len());
    ids.iter()
        .zip(values.iter())
        .take(got)
        .find(|(id, _)| **id == prop_id)
        .map(|(_, value)| *value)
        .ok_or_else(|| KmsError::Drm {
            op: "obj_get_properties",
            detail: format!("CRTC {crtc_id} has no property {prop_id}"),
        })
}

pub(super) fn crtc_gamma_lut_prop(fd: RawFd, crtc_id: u32) -> Result<Option<u32>, KmsError> {
    let mut props = DrmModeObjGetProperties {
        props_ptr: 0,
        prop_values_ptr: 0,
        count_props: 0,
        obj_id: crtc_id,
        obj_type: DRM_MODE_OBJECT_CRTC,
        pad: 0,
    };
    ioctl_mut(
        fd,
        DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
        &mut props,
        "obj_get_properties",
    )?;
    let prop_count = bounded_drm_count(props.count_props, MAX_DRM_PROPS, "obj_get_properties")?;
    let mut ids = vec![0u32; prop_count];
    let mut values = vec![0u64; prop_count];
    if !ids.is_empty() {
        props.props_ptr = ids.as_mut_ptr() as u64;
        props.prop_values_ptr = values.as_mut_ptr() as u64;
        ioctl_mut(
            fd,
            DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
            &mut props,
            "obj_get_properties",
        )?;
        let got = (props.count_props as usize).min(ids.len());
        ids.truncate(got);
    }
    for prop_id in ids {
        let mut prop = DrmModeGetProperty {
            values_ptr: 0,
            enum_blob_ptr: 0,
            prop_id,
            flags: 0,
            name: [0; DRM_PROP_NAME_LEN],
            count_values: 0,
            count_enum_blobs: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETPROPERTY, &mut prop, "get_property")?;
        if cstr_name(&prop.name) == "GAMMA_LUT" {
            return Ok(Some(prop_id));
        }
    }
    Ok(None)
}

pub(super) fn pick_output(
    fd: RawFd,
    want_w: u32,
    want_h: u32,
) -> Result<(u32, u32, DrmModeModeinfo, u32), KmsError> {
    let mut res = DrmModeCardRes {
        fb_id_ptr: 0,
        crtc_id_ptr: 0,
        connector_id_ptr: 0,
        encoder_id_ptr: 0,
        count_fbs: 0,
        count_crtcs: 0,
        count_connectors: 0,
        count_encoders: 0,
        min_width: 0,
        max_width: 0,
        min_height: 0,
        max_height: 0,
    };
    ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
    let conn_count = bounded_drm_count(res.count_connectors, MAX_DRM_OBJECTS, "get_resources")?;
    let crtc_count = bounded_drm_count(res.count_crtcs, MAX_DRM_OBJECTS, "get_resources")?;
    let mut connectors = vec![0u32; conn_count];
    let mut crtcs = vec![0u32; crtc_count];
    res.connector_id_ptr = if connectors.is_empty() {
        0
    } else {
        connectors.as_mut_ptr() as u64
    };
    res.crtc_id_ptr = if crtcs.is_empty() {
        0
    } else {
        crtcs.as_mut_ptr() as u64
    };
    res.encoder_id_ptr = 0;
    res.fb_id_ptr = 0;
    res.count_encoders = 0;
    res.count_fbs = 0;
    ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
    let got_conns = (res.count_connectors as usize).min(connectors.len());
    let got_crtcs = (res.count_crtcs as usize).min(crtcs.len());
    connectors.truncate(got_conns);
    crtcs.truncate(got_crtcs);

    for connector_id in connectors {
        let mut conn = DrmModeGetConnector {
            encoders_ptr: 0,
            modes_ptr: 0,
            props_ptr: 0,
            prop_values_ptr: 0,
            count_modes: 0,
            count_props: 0,
            count_encoders: 0,
            encoder_id: 0,
            connector_id,
            connector_type: 0,
            connector_type_id: 0,
            connection: 0,
            mm_width: 0,
            mm_height: 0,
            subpixel: 0,
            pad: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETCONNECTOR, &mut conn, "get_connector")?;
        if conn.connection != DRM_MODE_CONNECTED || conn.count_modes == 0 {
            continue;
        }
        let mode_count = bounded_drm_count(conn.count_modes, MAX_DRM_MODES, "get_connector")?;
        let enc_count = bounded_drm_count(conn.count_encoders, MAX_DRM_OBJECTS, "get_connector")?;
        let mut modes = vec![
            DrmModeModeinfo {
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
            };
            mode_count
        ];
        let mut enc_ids = vec![0u32; enc_count];
        conn.modes_ptr = modes.as_mut_ptr() as u64;
        conn.encoders_ptr = if enc_ids.is_empty() {
            0
        } else {
            enc_ids.as_mut_ptr() as u64
        };
        conn.props_ptr = 0;
        conn.prop_values_ptr = 0;
        conn.count_props = 0;
        ioctl_mut(fd, DRM_IOCTL_MODE_GETCONNECTOR, &mut conn, "get_connector")?;
        let got_modes = (conn.count_modes as usize).min(modes.len());
        let got_encs = (conn.count_encoders as usize).min(enc_ids.len());
        modes.truncate(got_modes);
        enc_ids.truncate(got_encs);
        let mode = modes
            .iter()
            .copied()
            .find(|m| u32::from(m.hdisplay) == want_w && u32::from(m.vdisplay) == want_h)
            .or_else(|| modes.first().copied())
            .ok_or(KmsError::NoConnectedOutput)?;
        let encoder_id = if conn.encoder_id != 0 {
            conn.encoder_id
        } else {
            enc_ids.first().copied().unwrap_or(0)
        };
        if encoder_id == 0 {
            continue;
        }
        let mut encoder = DrmModeGetEncoder {
            encoder_id,
            encoder_type: 0,
            crtc_id: 0,
            possible_crtcs: 0,
            possible_clones: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETENCODER, &mut encoder, "get_encoder")?;
        let crtc_id = if encoder.crtc_id != 0 {
            encoder.crtc_id
        } else {
            crtcs
                .iter()
                .enumerate()
                .find(|(idx, _)| {
                    u32::try_from(*idx)
                        .ok()
                        .and_then(|shift| 1u32.checked_shl(shift))
                        .is_some_and(|bit| encoder.possible_crtcs & bit != 0)
                })
                .map(|(_, id)| *id)
                .unwrap_or(0)
        };
        if crtc_id == 0 {
            continue;
        }
        let index = crtcs.iter().position(|&c| c == crtc_id).unwrap_or(0);
        return Ok((
            connector_id,
            crtc_id,
            mode,
            u32::try_from(index).unwrap_or(0),
        ));
    }
    Err(KmsError::NoConnectedOutput)
}

pub(super) fn destroy_dumb_handle(fd: RawFd, handle: u32) {
    if handle != 0 {
        let mut destroy = DrmModeDestroyDumb { handle };
        let _ = ioctl_mut(
            fd,
            DRM_IOCTL_MODE_DESTROY_DUMB,
            &mut destroy,
            "destroy_dumb",
        );
    }
}

pub(super) fn create_dumb(
    fd: RawFd,
    width: u32,
    height: u32,
    bpp: u32,
    fourcc: u32,
) -> Result<DumbBuf, KmsError> {
    let mut dumb = DrmModeCreateDumb {
        height,
        width,
        bpp,
        flags: 0,
        handle: 0,
        pitch: 0,
        size: 0,
    };
    ioctl_mut(fd, DRM_IOCTL_MODE_CREATE_DUMB, &mut dumb, "create_dumb")?;
    let size = match usize::try_from(dumb.size) {
        Ok(s) if s > 0 => s,
        _ => {
            destroy_dumb_handle(fd, dumb.handle);
            return Err(KmsError::Drm {
                op: "create_dumb",
                detail: "dumb buffer size is zero or exceeds usize".to_owned(),
            });
        }
    };
    let row_bytes = (width as usize).checked_mul((bpp / 8) as usize);
    let needed = (dumb.pitch as usize).checked_mul(height as usize);
    if row_bytes.is_none_or(|rb| (dumb.pitch as usize) < rb) || needed.is_none_or(|n| n > size) {
        destroy_dumb_handle(fd, dumb.handle);
        return Err(KmsError::Drm {
            op: "create_dumb",
            detail: "dumb buffer pitch or size is smaller than mode geometry".to_owned(),
        });
    }
    let mut map = DrmModeMapDumb {
        handle: dumb.handle,
        pad: 0,
        offset: 0,
    };
    if let Err(err) = ioctl_mut(fd, DRM_IOCTL_MODE_MAP_DUMB, &mut map, "map_dumb") {
        destroy_dumb_handle(fd, dumb.handle);
        return Err(err);
    }
    let map_offset = match i64::try_from(map.offset) {
        Ok(off) => off,
        Err(_) => {
            destroy_dumb_handle(fd, dumb.handle);
            return Err(KmsError::Drm {
                op: "map_dumb",
                detail: "dumb buffer map offset exceeds i64".to_owned(),
            });
        }
    };
    // SAFETY: DRM returned a valid map offset for this dumb handle on `fd`.
    let ptr = unsafe {
        mmap(
            ptr::null_mut(),
            size,
            PROT_READ | PROT_WRITE,
            MAP_SHARED,
            fd,
            map_offset,
        )
    };
    if ptr.is_null() || ptr as isize == -1 {
        let err = drm_err("mmap");
        destroy_dumb_handle(fd, dumb.handle);
        return Err(err);
    }
    let mut fb = DrmModeFbCmd2 {
        fb_id: 0,
        width,
        height,
        pixel_format: fourcc,
        flags: 0,
        handles: [dumb.handle, 0, 0, 0],
        pitches: [dumb.pitch, 0, 0, 0],
        offsets: [0; 4],
        modifier: [0; 4],
    };
    if let Err(err) = ioctl_mut(fd, DRM_IOCTL_MODE_ADDFB2, &mut fb, "addfb2") {
        // SAFETY: `ptr` is the mapping created above for `size` bytes.
        let _ = unsafe { munmap(ptr, size) };
        destroy_dumb_handle(fd, dumb.handle);
        return Err(err);
    }
    Ok(DumbBuf {
        handle: dumb.handle,
        fb_id: fb.fb_id,
        pitch: dumb.pitch,
        size,
        map: ptr.cast(),
    })
}
