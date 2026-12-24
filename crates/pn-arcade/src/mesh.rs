//! Procedural indexed 3D meshes and paired `gl.LINES` wireframe indices.

use crate::math::Vec3;
use crate::protocol::{CmdOp, MeshId, push_f32};
use core::f32::consts::TAU;

/// Interleaved vertex `(px, py, pz, nx, ny, nz)` (24 bytes stride).
pub struct MeshData {
    pub id: MeshId,
    pub verts: Vec<f32>,
    pub tris: Vec<u16>,
    pub lines: Vec<u16>,
}

impl MeshData {
    fn empty(id: MeshId) -> Self {
        Self {
            id,
            verts: Vec::new(),
            tris: Vec::new(),
            lines: Vec::new(),
        }
    }

    pub fn vertex_count(&self) -> usize {
        self.verts.len() / 6
    }

    fn add_box(&mut self, c: Vec3, h: Vec3) {
        let faces = [
            (
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
            ),
            (
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
            (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        ];
        for (n, u, v) in faces {
            let b = self.vertex_count() as u16;
            for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let p = Vec3::new(
                    c.x + (n.x + su * u.x + sv * v.x) * h.x,
                    c.y + (n.y + su * u.y + sv * v.y) * h.y,
                    c.z + (n.z + su * u.z + sv * v.z) * h.z,
                );
                push_v(&mut self.verts, p, n);
            }
            self.tris
                .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            self.lines
                .extend_from_slice(&[b, b + 1, b + 1, b + 2, b + 2, b + 3, b + 3, b]);
        }
    }

    /// Encode this mesh as a `CmdOp::UploadMesh` record.
    pub fn encode_upload(&self, out: &mut Vec<u8>) {
        out.push(CmdOp::UploadMesh as u8);
        out.push(self.id as u8);
        for v in [
            self.vertex_count() as u16,
            self.tris.len() as u16,
            self.lines.len() as u16,
        ] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for &v in &self.verts {
            push_f32(out, v);
        }
        for &i in self.tris.iter().chain(self.lines.iter()) {
            out.extend_from_slice(&i.to_le_bytes());
        }
    }
}

fn push_v(verts: &mut Vec<f32>, p: Vec3, n: Vec3) {
    let nn = n.normalize();
    verts.extend_from_slice(&[p.x, p.y, p.z, nn.x, nn.y, nn.z]);
}

fn add_prism(id: MeshId, sides: usize, radius: f32, half_h: f32, spike_scale: f32) -> MeshData {
    let mut m = MeshData::empty(id);
    for i in 0..sides {
        let a0 = TAU * (i as f32) / (sides as f32);
        let a1 = TAU * ((i + 1) as f32) / (sides as f32);
        let am = 0.5 * (a0 + a1);
        let p0 = Vec3::new(a0.cos() * radius, -half_h, a0.sin() * radius);
        let p1 = Vec3::new(a1.cos() * radius, -half_h, a1.sin() * radius);
        let p2 = Vec3::new(a1.cos() * radius, half_h, a1.sin() * radius);
        let p3 = Vec3::new(a0.cos() * radius, half_h, a0.sin() * radius);
        let n = Vec3::new(am.cos(), 0.0, am.sin());
        let b = m.vertex_count() as u16;
        for p in [p0, p1, p2, p3] {
            push_v(&mut m.verts, p, n);
        }
        m.tris
            .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        m.lines
            .extend_from_slice(&[b, b + 1, b + 1, b + 2, b + 2, b + 3]);
        for (pa, pb, apex_y) in [
            (p3, p2, half_h * spike_scale),
            (p1, p0, -half_h * spike_scale),
        ] {
            let apex = Vec3::new(0.0, apex_y, 0.0);
            let cb = m.vertex_count() as u16;
            let nc = pb.delta(pa).cross(apex.delta(pa)).normalize();
            for p in [pa, pb, apex] {
                push_v(&mut m.verts, p, nc);
            }
            m.tris.extend_from_slice(&[cb, cb + 1, cb + 2]);
            m.lines.extend_from_slice(&[cb, cb + 2, cb + 1, cb + 2]);
        }
    }
    m
}

fn add_torus(m: &mut MeshData, radii: (f32, f32), steps: (usize, usize), tilt_x: f32) {
    let (major, minor) = radii;
    let (segs, sides) = steps;
    let base = m.vertex_count() as u16;
    let (sx, cx) = tilt_x.sin_cos();
    for i in 0..segs {
        let (su, cu) = (TAU * (i as f32) / (segs as f32)).sin_cos();
        for j in 0..sides {
            let (sv, cv) = (TAU * (j as f32) / (sides as f32)).sin_cos();
            let (px, py, pz) = (
                (major + minor * cv) * cu,
                minor * sv,
                (major + minor * cv) * su,
            );
            let (nx, ny, nz) = (cv * cu, sv, cv * su);
            push_v(
                &mut m.verts,
                Vec3::new(px, py * cx - pz * sx, py * sx + pz * cx),
                Vec3::new(nx, ny * cx - nz * sx, ny * sx + nz * cx),
            );
        }
    }
    for i in 0..segs {
        let ni = (i + 1) % segs;
        for j in 0..sides {
            let nj = (j + 1) % sides;
            let a = base + (i * sides + j) as u16;
            let b = base + (ni * sides + j) as u16;
            let c = base + (ni * sides + nj) as u16;
            let d = base + (i * sides + nj) as u16;
            m.tris.extend_from_slice(&[a, b, c, a, c, d]);
            if j % 2 == 0 {
                m.lines.extend_from_slice(&[a, b]);
            }
        }
    }
}

/// Generate all 8 static procedural meshes at startup (`< 5 ms`).
pub fn build_all_meshes() -> Vec<MeshData> {
    let mut arch = MeshData::empty(MeshId::FrameArch);
    arch.add_box(Vec3::new(-4.4, 2.2, 0.0), Vec3::new(0.45, 2.6, 0.45));
    arch.add_box(Vec3::new(4.4, 2.2, 0.0), Vec3::new(0.45, 2.6, 0.45));
    arch.add_box(Vec3::new(0.0, 4.6, 0.0), Vec3::new(4.85, 0.4, 0.5));
    for sx in [-1.0f32, 1.0] {
        arch.add_box(Vec3::new(sx * 3.75, 4.05, 0.0), Vec3::new(0.35, 0.35, 0.52));
        arch.add_box(Vec3::new(sx * 4.4, 0.25, 0.0), Vec3::new(0.62, 0.25, 0.62));
    }
    let mut rail = MeshData::empty(MeshId::GuideRail);
    rail.add_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.06, 0.08, 22.0));
    let mut torus = MeshData::empty(MeshId::DoubleTorus);
    add_torus(&mut torus, (0.58, 0.14), (16, 8), 0.0);
    add_torus(&mut torus, (0.44, 0.09), (14, 6), 1.57);
    let mut shield = MeshData::empty(MeshId::ShieldWall);
    shield.add_box(Vec3::new(0.0, 0.7, 0.0), Vec3::new(1.05, 0.9, 0.08));
    shield.add_box(Vec3::new(0.0, 1.62, 0.0), Vec3::new(1.12, 0.09, 0.14));
    shield.add_box(Vec3::new(0.0, 0.08, 0.0), Vec3::new(1.12, 0.09, 0.14));
    let mut floor = MeshData::empty(MeshId::FloorGrid);
    floor.add_box(Vec3::new(0.0, -0.1, 0.0), Vec3::new(4.4, 0.1, 24.0));
    vec![
        arch,
        rail,
        add_prism(MeshId::HexPrism, 6, 0.58, 0.36, 1.15),
        add_prism(MeshId::SpikedOctahedron, 4, 0.62, 0.2, 3.6),
        torus,
        shield,
        add_prism(MeshId::Shard, 3, 0.16, 0.14, 2.2),
        floor,
    ]
}
