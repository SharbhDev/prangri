//! Draw command emission for the capsule simulation.

use super::*;

impl CapsuleGame {
    pub fn emit_draw_commands(&self, out: &mut Vec<u8>, aspect: f32) -> u32 {
        let aspect = if aspect.is_finite() && aspect > 0.0 {
            aspect
        } else {
            1.0
        };
        let mut draws = 0u32;
        let spec = self.kind.spec();
        let bg = if self.xray {
            [0.01f32, 0.05, 0.12]
        } else if self.focus_timer > 0.0 {
            spec.bg_focus_rgb
        } else {
            spec.bg_rgb
        };
        out.push(CmdOp::Clear as u8);
        for c in bg {
            push_f32(out, c);
        }

        let t = self.time_s;
        let boss = self.payloads.iter().find(|p| p.active && p.boss_hp > 0);
        let (boss_on, boss_near) = (boss.is_some(), boss.is_some_and(|p| p.z > -10.0));
        let overdrive = self.streak >= 6;
        let (shx, roll, fov, z_kick, cam_y) = if self.reduced_motion {
            (0.0, 0.0, 0.92, 0.0, 3.6)
        } else {
            let (shx, shy) = if self.shake_timer > 0.0 {
                let amp = self.shake_timer / 0.14;
                ((t * 65.0).sin() * 0.16 * amp, (t * 52.0).cos() * 0.10 * amp)
            } else if boss_near {
                ((t * 48.0).sin() * 0.035, (t * 41.0).cos() * 0.025)
            } else {
                (0.0, 0.0)
            };
            let roll = (LANE_X[usize::from(self.player_lane.min(2))] * 0.30 - self.cam_x) * 0.08;
            let fov = if overdrive { 0.98 } else { 0.92 } + (self.perfect_timer / 0.45) * 0.04;
            let z_kick = -self.recoil * 0.35 - if self.focus_timer > 0.0 { 0.45 } else { 0.0 }
                + self.wave_flash * 0.35;
            let y = 3.6 + shy - if boss_on { 0.18 } else { 0.0 };
            (shx, roll, fov, z_kick, y)
        };
        let (rs, rc) = roll.sin_cos();
        let eye = Vec3::new(self.cam_x + shx, cam_y, 7.6 + z_kick);
        let vp = Mat4::perspective(fov, aspect, 0.2, 80.0).combine(Mat4::look_at(
            eye,
            Vec3::new(0.0, 0.8, -12.0),
            Vec3::new(rs, rc, 0.0),
        ));
        out.push(CmdOp::SetCamera as u8);
        for v in vp.0 {
            push_f32(out, v);
        }
        for v in [eye.x, eye.y, eye.z, self.time_s, self.ripple] {
            push_f32(out, v);
        }

        let mode = if self.xray { 1u8 } else { 0u8 };
        let mut draw = |mesh: MeshId, m: Mat4, col: [f32; 4], mat: [f32; 4]| {
            out.push(CmdOp::DrawMesh as u8);
            out.push(mesh as u8);
            out.push(mode);
            for v in m.0 {
                push_f32(out, v);
            }
            for v in col {
                push_f32(out, v);
            }
            for v in mat {
                push_f32(out, v);
            }
            draws += 1;
        };

        draw(
            MeshId::FloorGrid,
            Mat4::translation(0.0, 0.0, -14.0),
            [0.04, 0.13, 0.20, 1.0],
            [0.25, 0.65, 0.0, 0.0],
        );
        let danger = self.hp <= 30;
        let breached = self.game_over && !self.victory;
        let arch_col = if breached {
            [0.28, 0.06, 0.08, 1.0]
        } else if danger {
            [0.30, 0.09, 0.12, 1.0]
        } else {
            spec.arch_rgba
        };
        let arch_speed = if overdrive {
            2.8
        } else {
            1.4 + f32::from(self.wave.saturating_sub(1)) * 0.35
        };
        let arch_em = if self.xray {
            0.3
        } else {
            (if overdrive || danger { 0.12 } else { 0.05 })
                + (self.time_s * spec.gate_pulse_hz).sin().abs() * 0.08
                + self.wave_flash * 0.45
        };
        for i in 0..5 {
            let z = -34.0 + i as f32 * 8.5 + (self.time_s * arch_speed) % 8.5;
            draw(
                MeshId::FrameArch,
                Mat4::translation(0.0, 0.0, z),
                arch_col,
                [0.65, 0.35, arch_em, 0.0],
            );
        }
        for rx in [-3.4f32, -1.15, 1.15, 3.4] {
            draw(
                MeshId::GuideRail,
                Mat4::translation(rx, 0.05, -14.0),
                [0.22, 0.74, 0.97, 1.0],
                [0.9, 0.2, 0.18, 0.0],
            );
        }
        let (sp_col, sp_em) = match (self.victory, danger || boss_on, overdrive) {
            (true, _, _) => (GREEN, 0.78),
            (_, true, _) => ([1.0, 0.22, 0.18, 1.0], 0.78),
            (_, _, true) => ([1.0, 0.86, 0.25, 1.0], 0.78),
            _ => (spec.shield_rgba, 0.32 + self.wave_flash * 0.5),
        };
        draw(
            MeshId::GuideRail,
            Mat4::trs([0.0, 4.28, -14.0], [2.4, 1.2, 1.0]),
            sp_col,
            [0.9, 0.15, sp_em, self.flash_timer * 3.0],
        );
        for wi in 0..4u8 {
            let wx = (f32::from(wi) - 1.5) * 0.72;
            let wnum = wi + 1;
            let (wcol, wem) = if wnum < self.wave || self.victory {
                (GREEN, 0.82)
            } else if wnum == self.wave {
                (if boss_on { RED } else { GOLD }, 0.88)
            } else {
                ([0.18, 0.24, 0.34, 1.0], 0.14)
            };
            draw(
                MeshId::HexPrism,
                Mat4::trs([wx, 4.48, INTERCEPT_Z], [0.22, 0.12, 0.22]),
                wcol,
                [0.88, 0.18, wem, self.flash_timer * 3.0],
            );
        }
        if overdrive || danger {
            let c_col = if danger { RED } else { GOLD };
            for cx in [-3.85f32, 3.85] {
                draw(
                    MeshId::GuideRail,
                    Mat4::trs([cx, 2.45, -14.0], [1.6, 1.4, 1.0]),
                    c_col,
                    [0.9, 0.15, 0.82, self.flash_timer * 3.0],
                );
            }
        }
        let hp_f = (self.hp.clamp(0, 100) as f32) / 100.0;
        let foc_f = (self.focus.clamp(0, 100) as f32) / 100.0;
        let hp_col = match (danger, hp_f > 0.6) {
            (true, _) => RED,
            (_, true) => GREEN,
            _ => [0.98, 0.75, 0.14, 1.0],
        };
        let foc_col = match (self.focus_timer > 0.0, self.focus >= 50) {
            (true, _) => CYAN,
            (_, true) => GOLD,
            _ => [0.28, 0.48, 0.68, 1.0],
        };
        let f_em = if self.focus >= 50 { 0.82 } else { 0.42 };
        let h_em = if danger { 0.88 } else { 0.52 };
        for (gx, frac, gcol, em) in [
            (-3.72f32, hp_f, hp_col, h_em),
            (3.72f32, foc_f, foc_col, f_em),
        ] {
            let h = (frac * 1.9).max(0.08);
            draw(
                MeshId::HexPrism,
                Mat4::trs([gx, 0.15 + h * 0.5, -5.5], [0.14, h, 0.14]),
                gcol,
                [0.85, 0.2, em, self.flash_timer * 3.0],
            );
        }
        if self.active_preset.is_some() {
            draw(
                MeshId::DoubleTorus,
                Mat4::trrs([0.0, 3.75, INTERCEPT_Z], t * 2.2, 1.57, [1.35, 1.35, 0.45]),
                GREEN,
                [0.9, 0.14, 0.82, self.flash_timer * 3.0],
            );
        }
        let lock_idx = self.target_in_lane(self.player_lane);
        let lock_perfect = lock_idx
            .is_some_and(|i| (INTERCEPT_Z - 2.2..=INTERCEPT_Z + 0.6).contains(&self.payloads[i].z));
        let mut lane_warn = [0.0f32; 3];
        for p in &self.payloads {
            if p.active && p.kind.miss_damage() > 0 && p.z > -8.5 {
                let li = usize::from(p.lane.min(2));
                lane_warn[li] = lane_warn[li].max(((p.z + 8.5) / 6.3).clamp(0.0, 1.0));
            }
        }
        for (i, &lx) in LANE_X.iter().enumerate() {
            let sel = i == usize::from(self.player_lane.min(2));
            let flash = self.shield_flash[i];
            let warn = lane_warn[i];
            let w_pulse = warn
                * if self.reduced_motion {
                    0.4
                } else {
                    0.45 + 0.45 * (t * 12.0).sin().abs()
                };
            let col = if sel && lock_perfect {
                GOLD
            } else if sel {
                spec.shield_rgba
            } else if warn > 0.25 {
                RED
            } else {
                [0.14, 0.28, 0.38, 1.0]
            };
            let z_off = if sel { self.recoil * 0.22 } else { 0.0 };
            let z = INTERCEPT_Z + z_off;
            let sh_y = match (breached, sel) {
                (true, _) => 0.15,
                (_, true) => 1.0,
                _ => 0.28 + warn * 0.42,
            };
            let sh_em = match (sel, lock_perfect, overdrive) {
                (true, true, _) => 0.85,
                (true, _, true) => 0.58,
                (true, _, _) => 0.38,
                _ => 0.06 + w_pulse * 0.60,
            };
            draw(
                MeshId::ShieldWall,
                Mat4::trs([lx, 0.0, z], [1.0, sh_y, 1.0]),
                col,
                [0.8, 0.25, sh_em, flash.max(w_pulse)],
            );
            if sel {
                draw(
                    MeshId::GuideRail,
                    Mat4::trs([lx, 0.03, -14.0], [2.6, 0.14, 1.0]),
                    col,
                    [0.85, 0.2, if lock_perfect { 0.78 } else { 0.36 }, flash],
                );
                for b in 0..self.streak.min(4) {
                    let bx = lx + (b as f32 - 1.5) * 0.42;
                    let by = 2.15 + (t * 3.2 + b as f32).sin() * 0.08;
                    draw(
                        MeshId::HexPrism,
                        Mat4::trs([bx, by, z], [0.18, 0.18, 0.18]),
                        spec.shield_rgba,
                        [0.8, 0.2, 0.65, flash],
                    );
                }
                if self.focus_timer > 0.0 {
                    draw(
                        MeshId::DoubleTorus,
                        Mat4::trrs([lx, 0.9, z], t * 1.4, 0.0, [1.65; 3]),
                        CYAN,
                        [0.85, 0.18, 0.72, 0.0],
                    );
                }
                for sx in [-1.06f32, 1.06] {
                    draw(
                        MeshId::HexPrism,
                        Mat4::trs([lx + sx, 0.72, z], [0.14, 1.35, 0.14]),
                        col,
                        [0.9, 0.18, if lock_perfect { 0.9 } else { 0.45 }, flash],
                    );
                }
                if self.perfect_hits >= 2 && !self.victory {
                    draw(
                        MeshId::DoubleTorus,
                        Mat4::trrs([lx, 2.38, z], t * 3.4, 0.35, [0.55; 3]),
                        GOLD,
                        [0.92, 0.14, 0.9, flash],
                    );
                }
            }
            if flash > 0.08 && !self.reduced_motion {
                let rs = 0.85 + (1.0 - flash) * 1.15;
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs([lx, 0.85, z], 0.0, 1.57, [rs, rs, rs * 0.35]),
                    col,
                    [0.9, 0.15, flash * 0.9, flash],
                );
            }
            if self.victory {
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs([lx, 2.6, INTERCEPT_Z], t * 2.0 + i as f32, 0.0, [0.85; 3]),
                    GOLD,
                    [0.92, 0.14, 0.9, 0.0],
                );
            }
        }
        if self.focus_timer > 0.0 && !self.reduced_motion {
            let fz = -6.0 - ((t * 9.0) % 20.0);
            draw(
                MeshId::DoubleTorus,
                Mat4::trrs([0.0, 1.9, fz], t * 1.6, 1.57, [3.2, 2.4, 0.35]),
                CYAN,
                [0.9, 0.14, 0.72, 0.0],
            );
        }
        if self.wave_flash > 0.05 && !self.reduced_motion {
            let wf = self.wave_flash;
            let wz = INTERCEPT_Z - (1.0 - wf) * 26.0;
            let ws = 2.6 + (1.0 - wf) * 1.4;
            draw(
                MeshId::DoubleTorus,
                Mat4::trrs([0.0, 1.85, wz], 0.0, 1.57, [ws, ws, 0.55]),
                GOLD,
                [0.92, 0.14, 0.92 * wf, wf],
            );
        }
        if self.recoil > 0.12 && !self.reduced_motion {
            let blen = ((INTERCEPT_Z - self.last_hit_z).abs() / 44.0).max(0.03);
            draw(
                MeshId::GuideRail,
                Mat4::trs(
                    [
                        LANE_X[usize::from(self.last_hit_lane.min(2))],
                        0.95,
                        (INTERCEPT_Z + self.last_hit_z) * 0.5,
                    ],
                    [1.8 * self.recoil, 1.4 * self.recoil, blen],
                ),
                self.last_hit_color,
                [0.9, 0.12, 0.95, 1.0],
            );
        }
        for (idx, p) in self.payloads.iter().enumerate() {
            if !p.active {
                continue;
            }
            let x = LANE_X[usize::from(p.lane.min(2))];
            let weave = if self.reduced_motion {
                0.0
            } else {
                (self.time_s * 2.4 + p.z * 0.28).sin() * spec.drift_amp
            };
            let bob = (self.time_s * 3.0 + p.z * 0.2).sin() * 0.14;
            let rot = match p.kind.mesh() {
                MeshId::SpikedOctahedron => Mat4::rotate_y(self.time_s * 3.4 + p.z * 0.2)
                    .combine(Mat4::rotate_x((self.time_s * 2.2).sin() * 0.35)),
                MeshId::DoubleTorus => Mat4::rotate_y(self.time_s * 1.9 + p.z * 0.15)
                    .combine(Mat4::rotate_x(self.time_s * 2.3)),
                _ => Mat4::rotate_y(self.time_s * 0.85 + p.z * 0.12).combine(Mat4::rotate_x(0.18)),
            };
            let col = p.kind.color(self.cvd_safe, self.high_contrast);
            let sc = if p.boss_hp > 0 { 1.65 } else { 1.0 };
            let pt = [x + weave, 0.95 + bob, p.z];
            let pos = Mat4::translation(pt[0], pt[1], pt[2]);
            draw(
                p.kind.mesh(),
                pos.combine(rot).combine(Mat4::scale(sc, sc, sc)),
                col,
                [0.55, 0.28, 0.24, self.flash_timer * 4.0],
            );
            if p.z < -27.5 && !self.reduced_motion {
                let e = ((p.z - SPAWN_Z) / 4.5).clamp(0.0, 1.0);
                let ps = 1.65 - e * 0.85;
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs([x, 0.95, SPAWN_Z + 1.2], t * 5.0, 1.57, [ps, ps, 0.35]),
                    col,
                    [0.9, 0.14, (1.0 - e) * 0.9, 0.0],
                );
            }
            let in_perf = (INTERCEPT_Z - 2.2..=INTERCEPT_Z + 0.6).contains(&p.z);
            draw(
                MeshId::HexPrism,
                Mat4::trs([x + weave, 0.03, p.z], [sc * 0.92, 0.04, sc * 0.92]),
                if in_perf { [1.0, 0.88, 0.25, 1.0] } else { col },
                [0.75, 0.25, if in_perf { 0.85 } else { 0.35 }, 0.0],
            );
            if Some(idx) == lock_idx {
                let pulse = if self.reduced_motion {
                    0.0
                } else {
                    (t * 14.0).sin() * 0.08
                };
                let r_sc = (if p.boss_hp > 0 {
                    2.2
                } else if in_perf {
                    1.15
                } else {
                    1.38
                }) + pulse;
                let r_col = if in_perf { GOLD } else { CYAN };
                let lry = t * if in_perf { 4.2 } else { 1.8 };
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs(pt, lry, 0.75, [r_sc; 3]),
                    r_col,
                    [0.9, 0.15, if in_perf { 0.95 } else { 0.55 }, 0.0],
                );
                let slen = ((INTERCEPT_Z - p.z).abs() / 44.0).max(0.02);
                draw(
                    MeshId::GuideRail,
                    Mat4::trs(
                        [x + weave * 0.5, 0.07, (INTERCEPT_Z + p.z) * 0.5],
                        [if in_perf { 1.35 } else { 0.75 }, 0.6, slen],
                    ),
                    r_col,
                    [0.9, 0.12, if in_perf { 0.92 } else { 0.55 }, 0.0],
                );
            }
            if p.mutated && p.boss_hp == 0 {
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs(pt, -self.time_s * 5.2, self.time_s * 3.6, [1.12; 3]),
                    [0.98, 0.35, 0.22, 1.0],
                    [0.9, 0.16, 0.85, self.flash_timer * 4.0],
                );
            }
            if p.boss_hp > 0 {
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs(pt, -self.time_s * 2.2, 0.0, [1.9; 3]),
                    [0.98, 0.78, 0.22, 1.0],
                    [0.9, 0.15, 0.65, 0.0],
                );
                for bp in 0..p.boss_hp {
                    let bx = (f32::from(bp) - (f32::from(p.boss_hp) - 1.0) * 0.5) * 0.62;
                    draw(
                        MeshId::HexPrism,
                        Mat4::trrs([pt[0] + bx, 2.55 + bob, p.z], t * 3.0, 0.0, [0.24; 3]),
                        [0.98, 0.35, 0.25, 1.0],
                        [0.85, 0.2, 0.75, self.flash_timer * 4.0],
                    );
                }
                draw(
                    MeshId::SpikedOctahedron,
                    Mat4::trrs([pt[0], 3.18 + bob, p.z], -self.time_s * 4.5, 0.0, [0.36; 3]),
                    [1.0, 0.28, 0.22, 1.0],
                    [0.92, 0.14, 0.9, self.flash_timer * 4.0],
                );
                if p.z > -16.0 && !self.reduced_motion {
                    let tlen = ((BREACH_Z - p.z).abs() / 44.0).max(0.02);
                    draw(
                        MeshId::GuideRail,
                        Mat4::trs(
                            [x + weave, 0.95 + bob, (p.z + BREACH_Z) * 0.5],
                            [1.25, 1.1, tlen],
                        ),
                        [1.0, 0.22, 0.18, 1.0],
                        [0.92, 0.12, 0.92, self.flash_timer * 4.0],
                    );
                }
                if p.boss_hp == 1 {
                    draw(
                        MeshId::DoubleTorus,
                        Mat4::trrs(pt, t * 5.0, 1.57, [2.35; 3]),
                        [1.0, 0.24, 0.18, 1.0],
                        [0.92, 0.12, 0.95, self.flash_timer * 4.0],
                    );
                    if !self.reduced_motion {
                        for s in [-1.0f32, 1.0] {
                            let a = t * 4.5 + if s > 0.0 { core::f32::consts::PI } else { 0.0 };
                            let (ox, oz) = (pt[0] + a.cos() * 1.45, p.z + a.sin() * 1.45);
                            draw(
                                MeshId::SpikedOctahedron,
                                Mat4::trrs(
                                    [ox, pt[1] + 0.35, oz],
                                    -t * 6.0 * s,
                                    t * 3.0,
                                    [0.32; 3],
                                ),
                                GOLD,
                                [0.92, 0.14, 0.92, self.flash_timer * 4.0],
                            );
                        }
                    }
                }
            }
        }
        for s in &self.shards {
            let rot = Mat4::rotate_y(s.life * 8.0).combine(Mat4::rotate_x(s.life * 6.0));
            draw(
                MeshId::Shard,
                Mat4::translation(s.x, s.y, s.z).combine(rot),
                s.color,
                [0.8, 0.2, 0.5, 0.0],
            );
        }
        if !self.reduced_motion {
            let m_col = match (danger, overdrive) {
                (true, _) => RED,
                (_, true) => GOLD,
                _ => CYAN,
            };
            for m in 0..6u32 {
                let mf = m as f32;
                let mx = if m % 2 == 0 { -3.15 } else { 3.15 } + (t * 1.4 + mf).sin() * 0.35;
                let my = 1.45 + (t * 1.9 + mf * 1.3).cos() * 0.65;
                let mz = -4.0 - ((mf * 4.8 + t * (2.2 + mf * 0.25)) % 28.0);
                draw(
                    MeshId::Shard,
                    Mat4::trrs([mx, my, mz], t * 2.5 + mf, 0.0, [0.38; 3]),
                    m_col,
                    [0.85, 0.2, 0.65, 0.0],
                );
            }
        }
        draws
    }
}
