//! 골격·애니메이션 화면(웹 rig 모드, anim 모드, alayers.js, asave.js 일부, view.js 시트).
//! 그리기 / 골격 / 애니메이션 세 화면을 위쪽 줄에서 바꿔요.

use super::*;
use crate::anim::{self, ALayer, Anim, Comp, Frame, Prep, Rig, BONE_PARTS, OFFKEYS};
use crate::animio;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Draw,
    Rig,
    Anim,
    Space,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ATool {
    #[default]
    Pose,
    Pen,
    Erase,
    Pick,
    Fill,
    Line,
    Rect,
    Shade,
    Sel,
    Lasso,
    Wand,
    Grad,
    Smudge,
    Reduce,
    Swap,
    VPen,
}

pub(super) enum ADrag {
    Move {
        k: String,
        s: Pos2,
        orig: [f64; 2],
        pushed: bool,
    },
    Rot {
        part: String,
        jq: [f64; 2],
        a0: f64,
        pushed: bool,
    },
    Joint {
        part: String,
        s: Pos2,
        orig: [f64; 2],
        pushed: bool,
    },
    Pan,
}

pub(super) struct AnimState {
    pub mode: Mode,
    pub(super) prep: Option<Prep>,
    pub(super) cur: usize,
    pub(super) fi: usize,
    pub(super) playing: bool,
    acc: f32,
    sel_k: String,
    rsel: Option<String>,
    onion: bool,
    bones: bool,
    pub(super) tool: ATool,
    pub(super) ly: String,
    pub(super) undo: Vec<String>,
    pub(super) redo: Vec<String>,
    k: usize,
    tween_n: usize,
    baked: bool,
    drag: Option<ADrag>,
    gen: u64,
    tex: Option<(TextureHandle, (usize, usize, u64))>,
    onion_tex: Option<TextureHandle>,
    pub(super) comp: Option<Comp>,
    thumbs: Vec<TextureHandle>,
    thumbs_key: Option<(usize, u64)>,
    pushed_dur: bool,
    /// 장 목록에서 끌고 있는 장
    tl_drag: Option<usize>,
    /// 장 목록이 마지막으로 따라간 장(재생 중 보이게 굴려요)
    tl_seen: Option<usize>,
    fine: bool,
    flip: bool,
    pushed_mods: bool,
}

impl Default for AnimState {
    fn default() -> Self {
        Self {
            mode: Mode::Draw,
            prep: None,
            cur: 0,
            fi: 0,
            playing: false,
            acc: 0.0,
            sel_k: "root".into(),
            rsel: None,
            onion: false,
            bones: true,
            tool: ATool::Pose,
            ly: "char".into(),
            undo: vec![],
            redo: vec![],
            k: 2,
            tween_n: 1,
            baked: true,
            drag: None,
            gen: 0,
            tex: None,
            onion_tex: None,
            comp: None,
            thumbs: vec![],
            thumbs_key: None,
            pushed_dur: false,
            tl_drag: None,
            tl_seen: None,
            fine: false,
            flip: false,
            pushed_mods: false,
        }
    }
}

fn img_of(w: usize, h: usize, px: &[Px]) -> egui::ColorImage {
    egui::ColorImage::new([w, h], px.iter().map(|p| c32(*p)).collect())
}

impl DotApp {
    // ---------- 화면 바꾸기 ----------
    pub(super) fn mode_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (m, t) in [(Mode::Draw, "그리기"), (Mode::Rig, "골격"), (Mode::Anim, "애니메이션"), (Mode::Space, "작업 공간")] {
                if ui.selectable_label(self.an.mode == m, t).clicked() && self.an.mode != m {
                    self.set_mode(m);
                }
            }
            if self.an.mode == Mode::Anim {
                ui.separator();
                ui.checkbox(&mut self.an.bones, "골격 선");
                if anim::sc(self.doc.w, self.doc.h) > 1 {
                    ui.checkbox(&mut self.an.fine, "1픽셀씩 옮기기").on_hover_text("부위를 끌거나 화살표로 옮길 때 실제 1픽셀 단위로");
                }
                if ui.checkbox(&mut self.an.onion, "앞 장 비치기").changed() {
                    self.an.tex = None;
                }
                ui.checkbox(&mut self.grid, "격자");
            }
            if self.an.mode == Mode::Space {
                self.space_bar(ui);
            }
            if self.an.mode == Mode::Rig {
                ui.separator();
                ui.weak("그림을 누르면 그 부위를 골라요. 화살표로 경계선을 옮겨요.");
            }
        });
    }

    pub(super) fn set_mode(&mut self, m: Mode) {
        self.close_tool_windows();
        self.doc.commit_floating();
        self.drag = None;
        self.an.drag = None;
        self.ap_reset();
        self.an.mode = m;
        if m != Mode::Draw {
            self.refresh_prep();
            self.an.cur = self.an.cur.min(self.doc.anims.len().saturating_sub(1));
            self.fit_next = true;
        } else {
            self.fit_next = true;
        }
        if m == Mode::Space {
            self.space_enter();
        }
    }

    /// 그림·골격 설정이 바뀌면 다시 준비해요
    pub(super) fn refresh_prep(&mut self) {
        if self.doc.outline_dirty {
            self.doc.refresh_outline();
        }
        let src = self.doc.composite_rig();
        let mut p = anim::ensure_rig(&src, self.doc.w, self.doc.h, self.doc.rig.clone());
        p.vl = self
            .doc
            .layers
            .iter()
            .filter(|l| l.is_vanim() && l.visible)
            .map(|l| anim::VaLayer { v: (**l.vec.as_ref().unwrap()).clone(), mods: l.mods.clone() })
            .collect();
        self.doc.rig = Some(p.rig.clone());
        self.an.prep = Some(p);
        self.bump();
    }

    pub(super) fn bump(&mut self) {
        self.an.gen += 1;
        self.an.tex = None;
    }

    pub(super) fn anim_reset(&mut self) {
        let mode = self.an.mode;
        self.an = AnimState::default();
        if mode != Mode::Draw {
            self.set_mode(mode);
        }
    }

    pub(super) fn cur_anim(&self) -> &Anim {
        &self.doc.anims[self.an.cur.min(self.doc.anims.len() - 1)]
    }
    pub(super) fn fi(&self) -> usize {
        self.an.fi % self.cur_anim().frames.len().max(1)
    }

    // ---------- 되돌리기(동작) ----------
    fn snap_a(&self) -> String {
        let joints = self.doc.rig.as_ref().map(|r| r.joints.clone()).unwrap_or_default();
        serde_json::to_string(&(&self.doc.anims, self.an.cur, self.an.fi, joints)).unwrap_or_default()
    }
    pub(super) fn push_a(&mut self) {
        let s = self.snap_a();
        self.an.redo.clear();
        self.an.undo.push(s);
        if self.an.undo.len() > 80 {
            self.an.undo.remove(0);
        }
        self.doc.dirty = true;
    }
    fn restore_a(&mut self, s: &str) {
        type Snap = (Vec<Anim>, usize, usize, BTreeMap<String, [f64; 2]>);
        if let Ok((a, c, f, j)) = serde_json::from_str::<Snap>(s) {
            self.doc.anims = a;
            self.an.cur = c.min(self.doc.anims.len() - 1);
            self.an.fi = f;
            if let Some(r) = &mut self.doc.rig {
                r.joints = j;
            }
            self.refresh_prep();
        }
    }
    pub(super) fn undo_a(&mut self, redo: bool) {
        let s = if redo { self.an.redo.pop() } else { self.an.undo.pop() };
        if let Some(s) = s {
            let now = if s.starts_with("RIG") {
                format!("RIG{}", serde_json::to_string(&self.doc.rig).unwrap_or_default())
            } else {
                self.snap_a()
            };
            if redo {
                self.an.undo.push(now);
            } else {
                self.an.redo.push(now);
            }
            if !self.restore_any(&s) {
                self.restore_a(&s);
            }
        }
    }
    /// 동작 고치기(되돌리기 기록 남김)
    pub(super) fn edit_a(&mut self, f: impl FnOnce(&mut Self)) {
        self.an.playing = false;
        self.push_a();
        f(self);
        let n = self.doc.anims.len();
        self.an.cur = self.an.cur.min(n - 1);
        let fl = self.cur_anim().frames.len();
        self.an.fi = self.an.fi.min(fl.saturating_sub(1));
        self.bump();
    }
    fn cur_frame_mut(&mut self) -> &mut Frame {
        let fi = self.fi();
        let c = self.an.cur;
        &mut self.doc.anims[c].frames[fi]
    }

    // ---------- 재생 ----------
    pub(super) fn anim_tick(&mut self, ctx: &egui::Context) {
        if self.an.mode != Mode::Anim || !self.an.playing || self.an.drag.is_some() || self.doc.anims.is_empty() {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.1) * 1000.0;
        self.an.acc += dt;
        let durs: Vec<u32> = self.cur_anim().frames.iter().map(|f| f.d.max(1)).collect();
        let n = durs.len().max(1);
        let mut fi = self.an.fi % n;
        let mut changed = false;
        let mut guard = 0;
        while self.an.acc >= durs[fi] as f32 && guard < 100 {
            self.an.acc -= durs[fi] as f32;
            fi = (fi + 1) % n;
            changed = true;
            guard += 1;
        }
        if changed {
            self.an.fi = fi;
            self.an.tex = None;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    pub(super) fn anim_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if self.adj.is_some() || self.dz.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.close_tool_windows();
            }
            return;
        }
        let (_mods, keys) = ctx.input(|i| {
            let k: Vec<(Key, egui::Modifiers)> = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
                    _ => None,
                })
                .collect();
            (i.modifiers, k)
        });
        // Ctrl+C·X·V 는 글쇠 대신 복사·붙여넣기 이벤트로 와요
        if self.an.mode == Mode::Anim {
            let (cp, ct, ps, sh) = ctx.input(|i| {
                let mut r = (false, false, false, i.modifiers.shift);
                for e in &i.events {
                    match e {
                        egui::Event::Copy => r.0 = true,
                        egui::Event::Cut => r.1 = true,
                        egui::Event::Paste(_) => r.2 = true,
                        _ => {}
                    }
                }
                r
            });
            if (cp || ct) && self.ap.sel.is_some() {
                self.ap_copy(ct);
            }
            if ps && self.clip.is_some() {
                self.ap_paste(sh);
            }
        }
        for (key, mods) in keys {
            if self.an.mode == Mode::Anim && self.ap_key(key, &mods) {
                continue;
            }
            if mods.command {
                match key {
                    Key::Z if mods.shift => self.mode_undo(true),
                    Key::Z => self.mode_undo(false),
                    Key::Y => self.mode_undo(true),
                    _ => {
                        self.file_key(key, &mods);
                    }
                }
                continue;
            }
            let d = match key {
                Key::ArrowLeft => Some((-1, 0)),
                Key::ArrowRight => Some((1, 0)),
                Key::ArrowUp => Some((0, -1)),
                Key::ArrowDown => Some((0, 1)),
                _ => None,
            };
            match (self.an.mode, d) {
                (Mode::Rig, Some((dx, dy))) => self.rig_adjust(dx, dy),
                (Mode::Anim, Some((dx, dy))) => self.nudge(dx as f64, dy as f64),
                (Mode::Anim, None) => match key {
                    Key::Space => self.an.playing = !self.an.playing,
                    Key::Comma => self.step_frame(-1),
                    Key::Period => self.step_frame(1),
                    Key::X => std::mem::swap(&mut self.primary, &mut self.secondary),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    /// 지금 화면의 되돌리기·다시 실행(단축키와 편집 메뉴가 같이 써요)
    pub(super) fn mode_undo(&mut self, redo: bool) {
        match self.an.mode {
            Mode::Draw if redo => {
                self.doc.redo();
            }
            Mode::Draw => {
                self.doc.undo();
            }
            // 골격 화면: 경계선 되돌리기는 동작 기록과 같이 써요
            Mode::Rig | Mode::Anim => self.undo_a(redo),
            Mode::Space => self.space_undo(redo),
        }
    }

    pub(super) fn mode_can_undo(&self, redo: bool) -> bool {
        let empty = match (self.an.mode, redo) {
            (Mode::Draw, false) => self.doc.undo.is_empty(),
            (Mode::Draw, true) => self.doc.redo.is_empty(),
            (Mode::Rig | Mode::Anim, false) => self.an.undo.is_empty(),
            (Mode::Rig | Mode::Anim, true) => self.an.redo.is_empty(),
            (Mode::Space, false) => self.ss.undo.is_empty(),
            (Mode::Space, true) => self.ss.redo.is_empty(),
        };
        !empty
    }

    fn step_frame(&mut self, d: i32) {
        self.an.playing = false;
        let n = self.cur_anim().frames.len() as i32;
        self.an.fi = ((self.fi() as i32 + d).rem_euclid(n)) as usize;
        self.an.tex = None;
    }

    // ---------- 골격 화면 ----------
    fn rig_adjust(&mut self, dx: i32, dy: i32) {
        let Some(k) = self.an.rsel.clone() else { return };
        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
        self.push_rig();
        let src = self.doc.composite();
        let (dw, dh) = (self.doc.w, self.doc.h);
        if let Some(r) = &mut self.doc.rig {
            anim::adjust_sel(r, &k, dx, dy, w, h);
            if !r.mf {
                anim::auto_face(&anim::Pic { w: dw, h: dh, px: &src }, r);
            }
            anim::fit_head(r);
        }
        self.refresh_prep();
    }

    fn push_rig(&mut self) {
        // 경계선도 동작 되돌리기 기록에 같이 남겨요(전체 골격 설정 포함)
        let s = serde_json::to_string(&self.doc.rig).unwrap_or_default();
        self.an.redo.clear();
        self.an.undo.push(format!("RIG{s}"));
        self.doc.dirty = true;
    }

    fn rig_canvas_overlay(&self, painter: &egui::Painter, origin: Pos2) {
        let Some(p) = &self.an.prep else { return };
        let z = self.zoom;
        let (w, h) = (p.w, p.h);
        let cell = |x: i32, y: i32| Rect::from_min_size(origin + Vec2::new(x as f32, y as f32) * z, Vec2::splat(z));
        let rsel = self.an.rsel.clone().unwrap_or_default();
        let want: Vec<u8> = if rsel.is_empty() || rsel.starts_with("eye") || rsel == "mouth" {
            (1..=8).collect()
        } else {
            vec![anim::part_id(&rsel)]
        };
        let alpha = if rsel.is_empty() { 70 } else { 110 };
        for i in 0..w * h {
            if p.src[i][3] == 0 || !want.contains(&p.pm[i]) {
                continue;
            }
            let c = anim::pcol(anim::PARTS[p.pm[i] as usize - 1]);
            painter.rect_filled(
                cell((i % w) as i32, (i / w) as i32),
                0.0,
                Color32::from_rgba_unmultiplied(c[0], c[1], c[2], alpha),
            );
        }
        let r = &p.rig;
        let line = |a: Pos2, b: Pos2, col: Color32| {
            painter.line_segment([a, b], Stroke::new(3.0, Color32::WHITE));
            painter.line_segment([a, b], Stroke::new(1.5, col));
        };
        let px = |x: f32, y: f32| origin + Vec2::new(x, y) * z;
        let (wf, hf) = (w as f32, h as f32);
        let pk = Color32::from_rgb(212, 20, 90);
        line(px(0.0, r.neck as f32), px(wf, r.neck as f32), pk);
        line(px(r.arm_l as f32, r.hip as f32), px(r.arm_r as f32, r.hip as f32), pk);
        let (at, ab) = anim::arm_rows(r);
        line(
            px(r.arm_l as f32, at as f32),
            px(r.arm_l as f32, ab as f32),
            Color32::from_rgb(255, 176, 0),
        );
        line(
            px(r.arm_r as f32, at as f32),
            px(r.arm_r as f32, ab as f32),
            Color32::from_rgb(255, 106, 0),
        );
        line(
            px(r.split as f32, r.hip as f32),
            px(r.split as f32, hf),
            Color32::from_rgb(22, 183, 122),
        );
        if r.ear > 0 {
            line(px(0.0, r.ear as f32), px(wf, r.ear as f32), Color32::from_rgb(224, 64, 251));
            line(
                px(r.ear_x as f32, 0.0),
                px(r.ear_x as f32, r.ear as f32),
                Color32::from_rgb(224, 64, 251),
            );
        }
        let rect = |rc: &anim::RectI, col: Color32, on: bool| {
            let rr = Rect::from_min_max(px(rc.x0 as f32, rc.y0 as f32), px((rc.x0 + rc.w) as f32, (rc.y0 + rc.h) as f32));
            painter.rect_stroke(rr, 0.0, Stroke::new(if on { 3.0 } else { 2.0 }, col), StrokeKind::Outside);
        };
        for (k, rc) in r.eye_r.iter().enumerate() {
            if let Some(rc) = rc {
                rect(rc, pk, rsel == format!("eye{k}"));
            }
        }
        if let Some(rc) = &r.mouth_r {
            rect(rc, Color32::from_rgb(47, 123, 255), rsel == "mouth");
        }
    }

    fn rig_click(&mut self, cell: (i32, i32)) {
        let Some(p) = &self.an.prep else { return };
        let r = &p.rig;
        let (x, y) = cell;
        for (k, rc) in r.eye_r.iter().enumerate() {
            if let Some(rc) = rc {
                if x >= rc.x0 && x < rc.x0 + rc.w && y >= rc.y0 && y < rc.y0 + rc.h {
                    self.an.rsel = Some(format!("eye{k}"));
                    return;
                }
            }
        }
        if let Some(rc) = &r.mouth_r {
            if x >= rc.x0 && x < rc.x0 + rc.w && y >= rc.y0 && y < rc.y0 + rc.h {
                self.an.rsel = Some("mouth".into());
                return;
            }
        }
        if x >= 0 && y >= 0 && (x as usize) < p.w && (y as usize) < p.h {
            let id = p.pm[y as usize * p.w + x as usize];
            self.an.rsel = (id > 0).then(|| anim::PARTS[id as usize - 1].to_string());
        }
    }

    pub(super) fn rig_panel(&mut self, ui: &mut egui::Ui) {
        let Some(p) = &self.an.prep else { return };
        let n = p.cnt.iter().filter(|c| **c > 0).count();
        ui.label(format!("{}×{} · 부위 {n}개", p.w, p.h));
        ui.horizontal_wrapped(|ui| {
            for k in [
                "head", "body", "armL", "armR", "legL", "legR", "earL", "earR", "eye0", "eye1", "mouth",
            ] {
                let name = match k {
                    "eye0" => "왼쪽 눈",
                    "eye1" => "오른쪽 눈",
                    "mouth" => "입",
                    _ => anim::pname(k),
                };
                if ui.selectable_label(self.an.rsel.as_deref() == Some(k), name).clicked() {
                    self.an.rsel = Some(k.into());
                }
            }
        });
        let help = match self.an.rsel.as_deref() {
            Some("head") => "↑↓ 목 경계(머리와 몸 사이 선)를 옮겨요.",
            Some("body") => "↑↓ 목과 다리 시작 선을 함께 옮겨요.",
            Some("armL") | Some("armR") => "↑↓ 팔 높이, ←→ 팔·몸 사이 선.",
            Some("legL") | Some("legR") => "↑↓ 다리 시작 선, ←→ 두 다리 사이 선.",
            Some("earL") | Some("earR") => "↑↓ 귀 아래 선, ←→ 두 귀 사이 선.",
            Some("eye0") | Some("eye1") => "깜빡임·웃는 눈이 그려질 상자예요. 화살표로 옮기고 아래에서 크기를 바꿔요.",
            Some("mouth") => "먹기·기쁨에서 벌어지는 입 상자예요.",
            _ => "부위를 고르면 화살표로 경계를 옮길 수 있어요.",
        };
        ui.weak(help);
        ui.horizontal(|ui| {
            for (t, d) in [("←", (-1, 0)), ("↑", (0, -1)), ("↓", (0, 1)), ("→", (1, 0))] {
                if ui.button(t).clicked() {
                    self.rig_adjust(d.0, d.1);
                }
            }
        });
        let rsel = self.an.rsel.clone().unwrap_or_default();
        if rsel.starts_with("eye") || rsel == "mouth" {
            ui.horizontal(|ui| {
                ui.label("크기");
                for (t, dw, dh) in [("가로 −", -1, 0), ("가로 +", 1, 0), ("세로 −", 0, -1), ("세로 +", 0, 1)] {
                    if ui.button(t).clicked() {
                        self.push_rig();
                        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
                        let s = anim::sc(self.doc.w, self.doc.h);
                        if let Some(r) = &mut self.doc.rig {
                            let link = r.eye_link && rsel.starts_with("eye");
                            let idx = if rsel == "eye0" {
                                Some(0)
                            } else if rsel == "eye1" {
                                Some(1)
                            } else {
                                None
                            };
                            let targets: Vec<usize> = match idx {
                                Some(i) if link => vec![i, 1 - i],
                                Some(i) => vec![i],
                                None => vec![],
                            };
                            if idx.is_none() {
                                if let Some(rc) = &mut r.mouth_r {
                                    anim::grow_rect(rc, dw, dh, s, w, h);
                                }
                            }
                            for t in targets {
                                if let Some(rc) = &mut r.eye_r[t] {
                                    anim::grow_rect(rc, dw, dh, s, w, h);
                                }
                            }
                            r.mf = true;
                        }
                        self.refresh_prep();
                    }
                }
            });
        }
        let mut link = self.doc.rig.as_ref().is_some_and(|r| r.eye_link);
        if ui.checkbox(&mut link, "두 눈 크기 같이").changed() {
            if let Some(r) = &mut self.doc.rig {
                r.eye_link = link;
            }
        }
        ui.horizontal(|ui| {
            if ui.button("자동으로 다시 나누기").clicked() {
                self.push_rig();
                self.doc.rig = None;
                self.refresh_prep();
                self.status = "자동으로 다시 나눴어요".into();
            }
            if ui.button("얼굴만 다시 찾기").clicked() {
                self.push_rig();
                if let Some(r) = &mut self.doc.rig {
                    r.mf = false;
                }
                self.refresh_prep();
            }
        });
    }

    // ---------- 애니메이션 화면: 캔버스 ----------
    fn ensure_anim_tex(&mut self, ctx: &egui::Context) {
        let Some(p) = &self.an.prep else { return };
        if self.doc.anims.is_empty() {
            self.doc.anims = anim::def_anims();
        }
        let key = (self.an.cur, self.fi(), self.an.gen);
        if self.an.tex.as_ref().is_some_and(|(_, k)| *k == key) {
            return;
        }
        let a = self.cur_anim();
        let fi = self.fi();
        let c = anim::composite(p, a, &a.frames[fi], true);
        let img = img_of(c.vw, c.vh, &c.px);
        let t = ctx.load_texture("anim", img, TextureOptions::NEAREST);
        self.an.onion_tex = if self.an.onion && a.frames.len() > 1 {
            let pf = &a.frames[(fi + a.frames.len() - 1) % a.frames.len()];
            let o = anim::composite(p, a, pf, false);
            Some(ctx.load_texture("onion", img_of(o.vw, o.vh, &o.px), TextureOptions::NEAREST))
        } else {
            None
        };
        self.an.tex = Some((t, key));
        self.an.comp = Some(c);
    }

    pub(super) fn anim_canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.an.prep.is_none() {
            self.refresh_prep();
        }
        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        let (vw, vh) = if self.an.mode == Mode::Anim {
            self.ensure_anim_tex(&ctx);
            self.an.comp.as_ref().map_or((self.doc.w, self.doc.h), |c| (c.vw, c.vh))
        } else {
            self.ensure_texture(&ctx);
            (self.doc.w, self.doc.h)
        };
        if self.fit_next {
            self.fit(avail.size(), vw, vh);
            self.fit_next = false;
        }
        let center = avail.center();
        let (pointer, scroll, zdelta, space, press_at) = ctx.input(|i| {
            let mut wheel = Vec2::ZERO;
            let mut press_at = None;
            for e in &i.events {
                match e {
                    egui::Event::MouseWheel { delta, .. } => wheel += *delta,
                    egui::Event::PointerButton { pos, pressed: true, .. } if press_at.is_none() => press_at = Some(*pos),
                    _ => {}
                }
            }
            (i.pointer.clone(), wheel, i.zoom_delta(), i.key_down(Key::Space), press_at)
        });
        let hover_pos = pointer.hover_pos().filter(|p| avail.contains(*p));
        if let (Some(p), true) = (hover_pos, resp.hovered()) {
            if zdelta != 1.0 {
                self.zoom_at(zdelta, p, center);
            } else if scroll.y != 0.0 {
                self.zoom_step(scroll.y > 0.0, p, center);
            }
        }
        let z = self.zoom;
        let size = Vec2::new(vw as f32, vh as f32) * z;
        let origin = self.px_snap(center + self.pan - size / 2.0);
        let to_f = move |p: Pos2| ((p.x - origin.x) / z, (p.y - origin.y) / z);
        if self.an.mode == Mode::Rig {
            self.hover = hover_pos.map(|p| {
                let (x, y) = to_f(p);
                (x.floor() as i32, y.floor() as i32)
            });
        }
        // 입력
        let press = press_at.or(pointer.press_origin());
        let amods = ctx.input(|i| i.modifiers);
        if self.an.drag.is_none() && self.ap.drag.is_none() && matches!(self.dialog, Dialog::None) && press.is_some_and(|p| avail.contains(p)) && resp.hovered() {
            let at = press.unwrap();
            if pointer.button_pressed(PointerButton::Middle) || (space && pointer.button_pressed(PointerButton::Primary)) {
                self.an.drag = Some(ADrag::Pan);
            } else if pointer.button_pressed(PointerButton::Primary) || pointer.button_pressed(PointerButton::Secondary) {
                let (fx, fy) = to_f(at);
                if self.an.mode == Mode::Rig {
                    self.rig_click((fx.floor() as i32, fy.floor() as i32));
                } else {
                    let sec = pointer.button_pressed(PointerButton::Secondary);
                    if self.an.mode == Mode::Anim && self.an.tool.is_ap() && !(amods.alt && !self.an.tool.is_sel() && self.an.tool != ATool::VPen) {
                        self.an.playing = false;
                        self.ap_press(fx as f64, fy as f64, sec, &amods);
                    } else if self.an.mode == Mode::Anim && self.an.tool.is_ap() {
                        // Alt+클릭 = 스포이드
                        let t = self.an.tool;
                        self.an.tool = ATool::Pick;
                        self.anim_press(fx as f64, fy as f64, sec, at);
                        self.an.tool = t;
                    } else {
                        self.anim_press(fx as f64, fy as f64, sec, at);
                    }
                }
            }
        }
        if self.an.mode == Mode::Anim {
            let pos = hover_pos.or(pointer.latest_pos());
            if let Some(pos) = pos {
                let (fx, fy) = to_f(pos);
                if self.ap.drag.is_some() {
                    if pointer.any_down() {
                        self.ap_move(fx as f64, fy as f64, amods.alt);
                    } else {
                        self.ap_up();
                    }
                } else {
                    let (_, _, x, y) = self.ap_pt(fx as f64, fy as f64);
                    self.ap.hover = hover_pos.map(|_| (x, y));
                }
                if hover_pos.is_none() {
                    self.ap.hover = None;
                }
            } else if self.ap.drag.is_some() && !pointer.any_down() {
                self.ap_up();
            }
        }
        if let Some(d) = self.an.drag.take() {
            let down = pointer.any_down();
            let pos = hover_pos.or(pointer.latest_pos()).unwrap_or_default();
            let (fx, fy) = to_f(pos);
            self.an.drag = self.anim_drag(d, fx as f64, fy as f64, pos, down, pointer.delta());
        }
        // 그리기
        let z = self.zoom;
        let origin = self.px_snap(center + self.pan - Vec2::new(vw as f32, vh as f32) * z / 2.0);
        let crect = Rect::from_min_size(origin, Vec2::new(vw as f32, vh as f32) * z);
        let painter = ui.painter_at(avail);
        painter.rect_filled(avail, 0.0, Color32::from_gray(38));
        let uv1 = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        if let Some(t) = &self.checker {
            let mut s = 1.0;
            while s * z < 8.0 {
                s *= 2.0;
            }
            painter.image(
                t.id(),
                crect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(vw as f32 / s / 2.0, vh as f32 / s / 2.0)),
                Color32::WHITE,
            );
        }
        let cell = |x: i32, y: i32| Rect::from_min_size(origin + Vec2::new(x as f32, y as f32) * z, Vec2::splat(z));
        if self.an.mode == Mode::Rig {
            if let Some(t) = &self.tex {
                painter.image(t.id(), crect, uv1, Color32::WHITE);
            }
            self.rig_canvas_overlay(&painter, origin);
        } else if let (Some(p), Some(c)) = (&self.an.prep, &self.an.comp) {
            let a = self.cur_anim();
            let fr = &a.frames[self.fi()];
            if let Some((x, y, w, h)) = anim::shadow_rect(p, fr, c.m) {
                painter.rect_filled(
                    Rect::from_min_max(cell(x, y).min, cell(x + w - 1, y + h - 1).max),
                    0.0,
                    Color32::from_rgba_unmultiplied(41, 51, 31, 56),
                );
            }
            if let Some(t) = &self.an.onion_tex {
                painter.image(t.id(), crect, uv1, Color32::from_white_alpha(77));
            }
            if let Some((t, _)) = &self.an.tex {
                painter.image(t.id(), crect, uv1, Color32::WHITE);
            }
            // 고른 부위 표시
            if self.an.tool == ATool::Pose {
                let want = anim::sel_ids(&self.an.sel_k);
                let col = if self.an.sel_k == "root" {
                    [255, 255, 255]
                } else {
                    anim::pcol(anim::group(&self.an.sel_k).first().copied().unwrap_or("body"))
                };
                for (j, id) in c.ids.iter().enumerate() {
                    if *id > 0 && want.contains(id) {
                        let cc = if self.an.sel_k == "root" {
                            col
                        } else {
                            anim::pcol(anim::PARTS[*id as usize - 1])
                        };
                        painter.rect_filled(
                            cell((j % c.vw) as i32, (j / c.vw) as i32),
                            0.0,
                            Color32::from_rgba_unmultiplied(cc[0], cc[1], cc[2], 90),
                        );
                    }
                }
            }
            if self.grid && z >= 6.0 {
                let g = Stroke::new(1.0, Color32::from_black_alpha(28));
                for x in 0..=c.vw {
                    let sx = origin.x + x as f32 * z;
                    painter.line_segment([Pos2::new(sx, crect.top()), Pos2::new(sx, crect.bottom())], g);
                }
                for y in 0..=c.vh {
                    let sy = origin.y + y as f32 * z;
                    painter.line_segment([Pos2::new(crect.left(), sy), Pos2::new(crect.right(), sy)], g);
                }
            }
            // 캐릭터 칸 테두리(점선 대신 옅은 선)
            let m = c.m as f32;
            let inner = Rect::from_min_size(origin + Vec2::splat(m * z), Vec2::new(p.w as f32, p.h as f32) * z);
            painter.rect_stroke(
                inner,
                0.0,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(41, 51, 31, 160)),
                StrokeKind::Middle,
            );
            if self.an.bones && self.an.tool == ATool::Pose {
                let defs = anim::bone_defs(p);
                let sel = anim::group(&self.an.sel_k);
                for part in BONE_PARTS {
                    let Some(d) = defs.get(part) else { continue };
                    let ja = anim::joint_pos(p, fr, c.m, part, d.j, &defs);
                    let jb = anim::joint_pos(p, fr, c.m, part, d.e, &defs);
                    let pa = origin + Vec2::new(ja[0] as f32, ja[1] as f32) * z;
                    let pb = origin + Vec2::new(jb[0] as f32, jb[1] as f32) * z;
                    let on = sel.contains(&part) || self.an.sel_k == "root";
                    let cc = anim::pcol(part);
                    let col = Color32::from_rgba_unmultiplied(cc[0], cc[1], cc[2], if on { 255 } else { 140 });
                    painter.line_segment(
                        [pa, pb],
                        Stroke::new(if on { 7.0 } else { 5.0 }, Color32::from_white_alpha(if on { 255 } else { 140 })),
                    );
                    painter.line_segment([pa, pb], Stroke::new(if on { 4.0 } else { 3.0 }, col));
                    painter.circle_filled(pb, 2.5, col);
                    painter.circle_filled(pa, if on { 6.0 } else { 5.0 }, Color32::WHITE);
                    painter.circle_filled(pa, if on { 4.0 } else { 3.0 }, col);
                    if d.moved {
                        painter.circle_stroke(pa, if on { 8.5 } else { 7.5 }, Stroke::new(1.5, Color32::from_rgb(27, 15, 23)));
                    }
                }
            }
        }
        if self.an.mode == Mode::Anim {
            self.ap_overlay(&painter, origin, z);
        }
        painter.rect_stroke(crect, 0.0, Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Outside);
        if resp.hovered() {
            ctx.set_cursor_icon(match self.an.tool {
                ATool::Pose => egui::CursorIcon::Grab,
                _ => egui::CursorIcon::Crosshair,
            });
        }
    }

    fn anim_press(&mut self, fx: f64, fy: f64, sec: bool, at: Pos2) {
        self.an.playing = false;
        match self.an.tool {
            ATool::Pick => {
                if let Some(c) = &self.an.comp {
                    let (x, y) = (fx.floor() as i64, fy.floor() as i64);
                    if x >= 0 && y >= 0 && (x as usize) < c.vw && (y as usize) < c.vh {
                        let p = c.px[y as usize * c.vw + x as usize];
                        if p[3] != 0 {
                            if sec {
                                self.secondary = p;
                            } else {
                                self.set_primary(p, false);
                            }
                            // 한 번 찍으면 바로 연필로 (Alt+클릭은 쓰던 도구로 돌아가요)
                            self.an.tool = ATool::Pen;
                            self.status = format!("색을 골랐어요: {} · 연필로 바꿨어요", color::hex(p));
                        }
                    }
                }
            }
            ATool::Pen
            | ATool::Erase
            | ATool::Fill
            | ATool::Line
            | ATool::Rect
            | ATool::Shade
            | ATool::Sel
            | ATool::Lasso
            | ATool::Wand
            | ATool::Grad
            | ATool::Smudge
            | ATool::Reduce
            | ATool::Swap
            | ATool::VPen => {}
            ATool::Pose => {
                let Some(p) = &self.an.prep else { return };
                let Some(c) = &self.an.comp else { return };
                let fr = self.cur_anim().frames[self.fi()].clone();
                if self.an.bones {
                    let defs = anim::bone_defs(p);
                    let rad = (13.0 / self.zoom as f64).max(1.0);
                    let mut best = None;
                    let mut bd = rad;
                    for part in BONE_PARTS {
                        let Some(d) = defs.get(part) else { continue };
                        let q = anim::joint_pos(p, &fr, c.m, part, d.j, &defs);
                        let dd = (q[0] - fx).hypot(q[1] - fy);
                        if dd <= bd {
                            bd = dd;
                            best = Some((part, *d));
                        }
                    }
                    if let Some((part, d)) = best {
                        self.an.sel_k = part.into();
                        self.an.drag = Some(ADrag::Joint {
                            part: part.into(),
                            s: Pos2::new(fx as f32, fy as f32),
                            orig: d.j,
                            pushed: false,
                        });
                        return;
                    }
                    let mut bd = (11.0 / self.zoom as f64).max(0.9);
                    let mut best = None;
                    for part in BONE_PARTS {
                        let Some(d) = defs.get(part) else { continue };
                        let q = anim::joint_pos(p, &fr, c.m, part, d.e, &defs);
                        let dd = (q[0] - fx).hypot(q[1] - fy);
                        if dd <= bd {
                            bd = dd;
                            best = Some((part, *d));
                        }
                    }
                    if let Some((part, d)) = best {
                        self.an.sel_k = part.into();
                        let jq = anim::joint_pos(p, &fr, c.m, part, d.j, &defs);
                        let a0 = (fy - jq[1]).atan2(fx - jq[0]) - fr.rot_of(part).to_radians();
                        self.an.drag = Some(ADrag::Rot {
                            part: part.into(),
                            jq,
                            a0,
                            pushed: false,
                        });
                        return;
                    }
                }
                let (x, y) = (fx.floor() as i64, fy.floor() as i64);
                let id = if x >= 0 && y >= 0 && (x as usize) < c.vw && (y as usize) < c.vh {
                    c.ids[y as usize * c.vw + x as usize]
                } else {
                    0
                };
                if id > 0 && (id as usize) <= anim::PARTS.len() {
                    let part = anim::PARTS[id as usize - 1];
                    if !anim::group(&self.an.sel_k).contains(&part) || self.an.sel_k == part {
                        if !(["upper", "arms", "ears", "root"].contains(&self.an.sel_k.as_str())
                            && anim::group(&self.an.sel_k).contains(&part))
                        {
                            self.an.sel_k = part.into();
                        }
                    }
                }
                let k = self.an.sel_k.clone();
                let orig = fr.off(&k).unwrap_or([0.0, 0.0]);
                let _ = at;
                self.an.drag = Some(ADrag::Move {
                    k,
                    s: Pos2::new(fx as f32, fy as f32),
                    orig,
                    pushed: false,
                });
            }
        }
    }

    fn anim_drag(&mut self, d: ADrag, fx: f64, fy: f64, _pos: Pos2, down: bool, delta: Vec2) -> Option<ADrag> {
        let s = anim::sc(self.doc.w, self.doc.h) as f64;
        match d {
            ADrag::Pan => {
                self.pan += delta;
                down.then_some(ADrag::Pan)
            }
            ADrag::Move {
                k,
                s: st,
                orig,
                mut pushed,
            } => {
                let stp = self.an_step();
                let du = ((fx - st.x as f64) / (s * stp)).round() * stp;
                let dv = ((fy - st.y as f64) / (s * stp)).round() * stp;
                let nv = [orig[0] + du, orig[1] + dv];
                let v = self.cur_anim().frames[self.fi()].off(&k).unwrap_or([0.0, 0.0]);
                if nv[0].clamp(-8.0, 8.0) != v[0] || nv[1].clamp(-8.0, 8.0) != v[1] {
                    if !pushed {
                        self.push_a();
                        pushed = true;
                    }
                    self.cur_frame_mut().set_off(&k, nv);
                    self.bump();
                }
                down.then_some(ADrag::Move { k, s: st, orig, pushed })
            }
            ADrag::Rot { part, jq, a0, mut pushed } => {
                let mut dg = ((fy - jq[1]).atan2(fx - jq[0]) - a0).to_degrees();
                dg = (dg + 540.0).rem_euclid(360.0) - 180.0;
                let nv = ((dg / anim::ROT_STEP).round() * anim::ROT_STEP).clamp(-anim::ROT_MAX, anim::ROT_MAX);
                if nv != self.cur_anim().frames[self.fi()].rot_of(&part) {
                    if !pushed {
                        self.push_a();
                        pushed = true;
                    }
                    self.cur_frame_mut().set_rot(&part, nv);
                    self.bump();
                }
                down.then_some(ADrag::Rot { part, jq, a0, pushed })
            }
            ADrag::Joint {
                part,
                s: st,
                orig,
                mut pushed,
            } => {
                let (w, h) = (self.doc.w as f64, self.doc.h as f64);
                let nx = ((orig[0] + fx - st.x as f64) * 2.0).round() / 2.0;
                let ny = ((orig[1] + fy - st.y as f64) * 2.0).round() / 2.0;
                let (nx, ny) = (nx.clamp(0.0, w), ny.clamp(0.0, h));
                let cur = self.doc.rig.as_ref().and_then(|r| r.joints.get(&part).copied());
                if cur != Some([nx, ny]) && (nx, ny) != (orig[0], orig[1]) {
                    if !pushed {
                        self.push_a();
                        pushed = true;
                    }
                    if let Some(r) = &mut self.doc.rig {
                        r.joints.insert(part.clone(), [nx, ny]);
                    }
                    if let Some(p) = &mut self.an.prep {
                        p.rig.joints.insert(part.clone(), [nx, ny]);
                    }
                    self.bump();
                }
                down.then_some(ADrag::Joint { part, s: st, orig, pushed })
            }
        }
    }

    /// 옮기는 단위: 32칸 기준 1칸, '1픽셀씩'이면 실제 1픽셀
    fn an_step(&self) -> f64 {
        let s = anim::sc(self.doc.w, self.doc.h).max(1) as f64;
        if self.an.fine && s > 1.0 {
            1.0 / s
        } else {
            1.0
        }
    }

    fn nudge(&mut self, dx: f64, dy: f64) {
        let k = self.an.sel_k.clone();
        let stp = self.an_step();
        self.edit_a(|me| {
            let fr = me.cur_frame_mut();
            let v = fr.off(&k).unwrap_or([0.0, 0.0]);
            let nv = if dx != 0.0 || dy != 0.0 {
                [v[0] + dx * stp, v[1] + dy * stp]
            } else {
                [0.0, 0.0]
            };
            fr.set_off(&k, nv);
        });
    }

    fn rot_nudge(&mut self, d: f64) {
        let k = self.an.sel_k.clone();
        let ks = anim::rot_keys(&k);
        if ks.is_empty() {
            return;
        }
        self.edit_a(|me| {
            let fr = me.cur_frame_mut();
            let cur = fr.rot_of(ks[0]);
            fr.set_rot(&k, if d == 0.0 { 0.0 } else { cur + d });
        });
    }

    // ---------- 애니메이션 화면: 패널 ----------
    pub(super) fn anim_panel(&mut self, ui: &mut egui::Ui) {
        if self.doc.anims.is_empty() {
            self.doc.anims = anim::def_anims();
        }
        // 미리보기(실제 크기 2배, '왼쪽 보기'면 좌우를 뒤집어 보여요)
        self.ensure_anim_tex(&ui.ctx().clone());
        if let Some(t) = self.an.tex.as_ref().map(|(t, _)| t.clone()) {
            let sz = t.resolution_vec2();
            let k = (160.0 / sz.x.max(sz.y)).clamp(1.0, 4.0).floor();
            let uv = if self.an.flip {
                Rect::from_min_max(Pos2::new(1.0, 0.0), Pos2::new(0.0, 1.0))
            } else {
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
            };
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(sz * k, Sense::hover());
                ui.painter().rect_filled(r, 0.0, Color32::from_gray(235));
                ui.painter().image(t.id(), r, uv, Color32::WHITE);
                ui.vertical(|ui| {
                    if ui.button(if self.an.playing { (ic(Icon::Pause), "멈춤") } else { (ic(Icon::Play), "재생") }).clicked() {
                        self.an.playing = !self.an.playing;
                    }
                    if ui.button("한 장 넘기기").clicked() {
                        self.step_frame(1);
                    }
                    ui.checkbox(&mut self.an.flip, "왼쪽 보기").on_hover_text("미리보기를 좌우로 뒤집어 반대쪽을 보는 모습을 확인해요");
                });
            });
        }
        egui::CollapsingHeader::new("동작")
            .default_open(true)
            .show(ui, |ui| self.anim_list_ui(ui));
        egui::CollapsingHeader::new("부위 움직이기")
            .default_open(true)
            .show(ui, |ui| self.pose_ui(ui));
        egui::CollapsingHeader::new("표정·효과")
            .default_open(false)
            .show(ui, |ui| self.face_ui(ui));
        egui::CollapsingHeader::new("동작 레이어")
            .default_open(false)
            .show(ui, |ui| self.alayer_ui(ui));
        self.vanim_panel(ui);
        egui::CollapsingHeader::new("저장")
            .default_open(false)
            .show(ui, |ui| self.anim_save_ui(ui));
    }

    fn anim_list_ui(&mut self, ui: &mut egui::Ui) {
        ui.weak("동작 고르기·재생·장은 아래 장 목록에 있어요");
        let mut name = self.cur_anim().name.clone();
        ui.horizontal(|ui| {
            ui.label("이름");
            if ui
                .add(egui::TextEdit::singleline(&mut name).desired_width(120.0).char_limit(16))
                .lost_focus()
                && !name.trim().is_empty()
                && name != self.cur_anim().name
            {
                let n = name.trim().to_string();
                self.edit_a(|me| me.doc.anims[me.an.cur].name = n);
            }
            let mut lp = self.cur_anim().looped;
            if ui.checkbox(&mut lp, "반복").changed() {
                self.edit_a(|me| me.doc.anims[me.an.cur].looped = lp);
            }
        });
        let a = self.cur_anim();
        ui.weak(format!("{}장 · 한 바퀴 {:.2}초", a.frames.len(), a.total_ms() as f64 / 1000.0));
        ui.horizontal_wrapped(|ui| {
            if ui.button("새 동작").clicked() {
                self.edit_a(|me| {
                    let id = me.new_anim_id();
                    let mut f2 = Frame {
                        d: 200,
                        ..Default::default()
                    };
                    f2.upper = Some([0.0, 1.0]);
                    me.doc.anims.push(Anim {
                        name: format!("새 동작 {}", &id[4..]),
                        id,
                        looped: true,
                        frames: vec![
                            Frame {
                                d: 200,
                                ..Default::default()
                            },
                            f2,
                        ],
                        layers: vec![],
                        ly_d: Default::default(),
                        extra: Default::default(),
                    });
                    me.an.cur = me.doc.anims.len() - 1;
                    me.an.fi = 0;
                });
            }
            if ui.button("복사").clicked() {
                self.edit_a(|me| {
                    let mut a = me.cur_anim().clone();
                    a.id = me.new_anim_id();
                    a.name = format!("{} 복사", a.name).chars().take(16).collect();
                    me.doc.anims.insert(me.an.cur + 1, a);
                    me.an.cur += 1;
                    me.an.fi = 0;
                });
            }
            if ui.button("지우기").clicked() {
                self.edit_a(|me| {
                    let id = me.cur_anim().id.clone();
                    if let Some(d) = anim::def_anims().into_iter().find(|x| x.id == id) {
                        me.doc.anims[me.an.cur] = d;
                        me.status = "기본 동작으로 되돌렸어요".into();
                    } else if me.doc.anims.len() > 1 {
                        me.doc.anims.remove(me.an.cur);
                        me.an.cur = 0;
                        me.status = "동작을 지웠어요. 되돌리기로 살릴 수 있어요".into();
                    }
                    me.an.fi = 0;
                });
            }
        });
    }

    fn new_anim_id(&self) -> String {
        let mut k = 1;
        while self.doc.anims.iter().any(|a| a.id == format!("anim{k}")) {
            k += 1;
        }
        format!("anim{k}")
    }

    fn ensure_thumbs(&mut self, ctx: &egui::Context) {
        let key = (self.an.cur, self.an.gen);
        if self.an.thumbs_key == Some(key) {
            return;
        }
        let Some(p) = &self.an.prep else { return };
        let a = self.cur_anim();
        self.an.thumbs = a
            .frames
            .iter()
            .enumerate()
            .map(|(i, fr)| {
                let c = anim::composite(p, a, fr, true);
                ctx.load_texture(format!("th{i}"), img_of(c.vw, c.vh, &c.px), TextureOptions::NEAREST)
            })
            .collect();
        self.an.thumbs_key = Some(key);
    }

    /// 장 길이 칸(끌거나 눌러서 숫자 입력). 한 번 끄는 동안은 되돌리기 한 번이에요.
    fn dur_edit(&mut self, ui: &mut egui::Ui, i: usize) -> egui::Response {
        let mut d = self.cur_anim().frames[i].d;
        let r = ui.add(egui::DragValue::new(&mut d).range(40..=2000).speed(5.0).suffix("ms"));
        if r.changed() {
            if !self.an.pushed_dur {
                self.push_a();
                self.an.pushed_dur = true;
            }
            self.an.playing = false;
            let c = self.an.cur;
            self.doc.anims[c].frames[i].d = d;
        }
        if r.drag_stopped() || r.lost_focus() {
            self.an.pushed_dur = false;
        }
        r
    }

    fn frame_copy(&mut self, i: usize) {
        self.edit_a(|me| {
            let c = me.an.cur;
            let f = me.doc.anims[c].frames[i].clone();
            me.doc.anims[c].frames.insert(i + 1, f);
            me.an.fi = i + 1;
        });
    }

    fn frame_del(&mut self, i: usize) {
        if self.cur_anim().frames.len() < 2 {
            return;
        }
        self.edit_a(|me| {
            let c = me.an.cur;
            me.doc.anims[c].frames.remove(i);
            me.an.fi = i.saturating_sub(1);
        });
    }

    /// 장 하나를 다른 자리로 옮겨요(to = 옮긴 뒤 그 장의 자리)
    fn frame_move(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        self.edit_a(|me| {
            let c = me.an.cur;
            let f = me.doc.anims[c].frames.remove(from);
            me.doc.anims[c].frames.insert(to, f);
            me.an.fi = to;
        });
    }

    fn speed_all(&mut self, k: f64) {
        self.edit_a(|me| {
            let c = me.an.cur;
            for f in &mut me.doc.anims[c].frames {
                f.d = (((f.d as f64 * k / 10.0).round() * 10.0) as u32).clamp(40, 2000);
            }
        });
    }

    /// 아래쪽 장 목록: 동작 고르기·재생·장 넘기기·길이·복사·지우기·중간 장 + 장 그림(끌어서 순서 바꾸기)
    pub(super) fn timeline_ui(&mut self, ui: &mut egui::Ui) {
        if self.doc.anims.is_empty() {
            self.doc.anims = anim::def_anims();
        }
        self.ensure_thumbs(ui.ctx());
        let fi = self.fi();
        let n = self.cur_anim().frames.len();
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let names: Vec<String> = self.doc.anims.iter().map(|a| a.name.clone()).collect();
            egui::ComboBox::from_id_salt("anim_sel")
                .width(110.0)
                .selected_text(&names[self.an.cur.min(names.len() - 1)])
                .show_ui(ui, |ui| {
                    for (i, nm) in names.iter().enumerate() {
                        if ui.selectable_label(i == self.an.cur, nm).clicked() {
                            self.an.cur = i;
                            self.an.fi = 0;
                            self.bump();
                        }
                    }
                });
            let play = if self.an.playing { (ic(Icon::Pause), "멈춤") } else { (ic(Icon::Play), "재생") };
            if ui.add(egui::Button::new(play).min_size(Vec2::new(64.0, 0.0))).on_hover_text("재생·멈춤 (Space)").clicked() {
                self.an.playing = !self.an.playing;
                self.an.acc = 0.0;
            }
            if ui.button(ic(Icon::Prev)).on_hover_text("앞 장 (,)").clicked() {
                self.step_frame(-1);
            }
            ui.label(format!("{} / {}", fi + 1, n));
            if ui.button(ic(Icon::Next)).on_hover_text("다음 장 (.)").clicked() {
                self.step_frame(1);
            }
            ui.separator();
            ui.label("길이");
            self.dur_edit(ui, fi).on_hover_text("끌어서 바꾸거나 눌러서 숫자를 넣어요");
            ui.separator();
            if ui.button((ic(Icon::Copy), "복사")).on_hover_text("이 장을 복사해 바로 뒤에 넣어요").clicked() {
                self.frame_copy(fi);
            }
            if ui.add_enabled(n > 1, egui::Button::new("장 지우기")).clicked() {
                self.frame_del(fi);
            }
            ui.separator();
            let a = self.cur_anim();
            let tgt = if n < 2 {
                None
            } else if fi + 1 < n {
                Some(fi + 1)
            } else if a.looped {
                Some(0)
            } else {
                None
            };
            ui.add(egui::DragValue::new(&mut self.an.tween_n).range(1..=8).suffix("장"));
            if ui
                .add_enabled(tgt.is_some(), egui::Button::new("중간 장"))
                .on_hover_text("이 장과 다음 장 사이에 움직임을 이어 주는 장을 넣어요")
                .clicked()
            {
                let j = tgt.unwrap();
                let nn = self.an.tween_n;
                self.edit_a(|me| {
                    let a = &me.doc.anims[me.an.cur];
                    let (dd, ins) = anim::tween(&a.frames[fi], &a.frames[j], nn);
                    let fr = &mut me.doc.anims[me.an.cur].frames;
                    fr[fi].d = dd;
                    for (k, f) in ins.into_iter().enumerate() {
                        fr.insert(fi + 1 + k, f);
                    }
                    me.an.fi = fi + 1;
                });
                self.status = format!("중간 장 {nn}장을 만들었어요");
            }
            ui.separator();
            if ui.button("빠르게").on_hover_text("모든 장을 조금씩 짧게").clicked() {
                self.speed_all(0.8);
            }
            if ui.button("느리게").on_hover_text("모든 장을 조금씩 길게").clicked() {
                self.speed_all(1.25);
            }
        });
        ui.add_space(2.0);
        // 장 그림 줄
        let thumbs = self.an.thumbs.clone();
        let mut rects: Vec<Rect> = Vec::with_capacity(n);
        let mut drop_to: Option<(usize, usize)> = None;
        let mut act: Option<(usize, u8)> = None;
        let follow = if self.an.tl_seen != Some(fi) {
            self.an.tl_seen = Some(fi);
            true
        } else {
            false
        };
        egui::ScrollArea::horizontal().id_salt("tl").scroll_source(egui::scroll_area::ScrollSource { scroll_bar: true, drag: egui::scroll_area::DragScroll::Never, mouse_wheel: true }).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for i in 0..n {
                    ui.vertical(|ui| {
                        ui.set_width(76.0);
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(76.0, 70.0), Sense::click_and_drag());
                        rects.push(r);
                        let sel = i == fi;
                        let dragging = self.an.tl_drag == Some(i);
                        let v = ui.visuals();
                        let bg = if sel { v.selection.bg_fill.gamma_multiply(0.35) } else { v.extreme_bg_color };
                        let stroke = if sel {
                            Stroke::new(2.0, v.selection.bg_fill)
                        } else if resp.hovered() {
                            Stroke::new(1.0, v.widgets.hovered.fg_stroke.color)
                        } else {
                            Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)
                        };
                        let p = ui.painter();
                        p.rect_filled(r, 6.0, bg);
                        if let Some(t) = thumbs.get(i) {
                            let tr = Rect::from_center_size(r.center(), Vec2::splat(60.0));
                            p.rect_filled(tr, 3.0, Color32::from_rgb(0xc2, 0xce, 0xa3));
                            p.image(t.id(), tr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), if dragging { Color32::from_white_alpha(90) } else { Color32::WHITE });
                        }
                        p.rect_stroke(r, 6.0, stroke, StrokeKind::Inside);
                        p.text(r.min + Vec2::new(5.0, 3.0), egui::Align2::LEFT_TOP, format!("{}", i + 1), egui::FontId::proportional(12.0), v.strong_text_color());
                        if sel && follow {
                            resp.scroll_to_me(Some(egui::Align::Center));
                        }
                        let resp = resp.on_hover_text("누르면 이 장으로 · 끌어서 순서 바꾸기 · 오른쪽 버튼 메뉴");
                        if resp.clicked() {
                            self.an.playing = false;
                            self.an.fi = i;
                            self.an.tex = None;
                        }
                        if resp.drag_started() {
                            self.an.tl_drag = Some(i);
                            self.an.playing = false;
                        }
                        if resp.drag_stopped() {
                            if let (Some(from), Some(pos)) = (self.an.tl_drag.take(), ui.ctx().pointer_latest_pos()) {
                                drop_to = Some((from, pos.x as usize));
                                // 실제 자리는 아래에서 칸 위치로 계산해요
                                let _ = from;
                            }
                        }
                        resp.context_menu(|ui| {
                            if ui.button("장 복사 (바로 뒤에)").clicked() {
                                act = Some((i, 0));
                                ui.close();
                            }
                            if ui.add_enabled(n > 1, egui::Button::new("장 지우기")).clicked() {
                                act = Some((i, 1));
                                ui.close();
                            }
                            if ui.add_enabled(i > 0, egui::Button::new("← 앞으로")).clicked() {
                                act = Some((i, 2));
                                ui.close();
                            }
                            if ui.add_enabled(i + 1 < n, egui::Button::new("뒤로 →")).clicked() {
                                act = Some((i, 3));
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("모든 장을 이 길이로").clicked() {
                                act = Some((i, 4));
                                ui.close();
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(4.0);
                            self.dur_edit(ui, i);
                        });
                    });
                }
                // 끝: 장 더하기
                let b = egui::Button::new(ic(Icon::Plus)).min_size(Vec2::new(44.0, 70.0));
                if ui.add(b).on_hover_text("지금 장을 복사해 바로 뒤에 넣어요").clicked() {
                    self.frame_copy(fi);
                }
            });
        });
        // 끄는 중: 놓을 자리 표시
        if let (Some(from), Some(pos)) = (self.an.tl_drag, ui.ctx().pointer_latest_pos()) {
            let to = Self::tl_slot(&rects, pos.x);
            let x = if to < rects.len() { rects[to].left() - 3.0 } else { rects.last().map_or(0.0, |r| r.right() + 3.0) };
            if let Some(r0) = rects.first() {
                ui.painter().vline(x, r0.y_range(), Stroke::new(3.0, ui.visuals().selection.bg_fill));
            }
            let _ = from;
            ui.ctx().request_repaint();
        }
        if let Some((from, _)) = drop_to {
            if let Some(pos) = ui.ctx().pointer_latest_pos() {
                let slot = Self::tl_slot(&rects, pos.x);
                let to = if slot > from { slot - 1 } else { slot };
                self.frame_move(from, to.min(n - 1));
            }
        }
        if let Some((i, k)) = act {
            match k {
                0 => self.frame_copy(i),
                1 => self.frame_del(i),
                2 => self.frame_move(i, i - 1),
                3 => self.frame_move(i, i + 1),
                _ => {
                    let d = self.cur_anim().frames[i].d;
                    self.edit_a(|me| {
                        let c = me.an.cur;
                        for f in &mut me.doc.anims[c].frames {
                            f.d = d;
                        }
                    });
                }
            }
        }
        ui.add_space(4.0);
    }

    /// 끌어 놓을 자리: 포인터가 어느 장의 가운데보다 왼쪽이면 그 장 앞
    fn tl_slot(rects: &[Rect], x: f32) -> usize {
        rects.iter().position(|r| x < r.center().x).unwrap_or(rects.len())
    }

    fn pose_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for k in OFFKEYS {
                if ui.selectable_label(self.an.sel_k == k, anim::pname(k)).clicked() {
                    self.an.sel_k = k.into();
                }
            }
        });
        let fr = self.cur_anim().frames[self.fi()].clone();
        let v = fr.off(&self.an.sel_k).unwrap_or([0.0, 0.0]);
        ui.label(format!(
            "{} 옮김: 가로 {} · 세로 {} (32 기준 칸)",
            anim::pname(&self.an.sel_k),
            v[0],
            v[1]
        ));
        ui.horizontal(|ui| {
            for (t, d) in [("←", (-1.0, 0.0)), ("↑", (0.0, -1.0)), ("↓", (0.0, 1.0)), ("→", (1.0, 0.0))] {
                if ui.button(t).clicked() {
                    self.nudge(d.0, d.1);
                }
            }
            if ui.button("제자리").clicked() {
                self.nudge(0.0, 0.0);
            }
        });
        let ks = anim::rot_keys(&self.an.sel_k);
        if !ks.is_empty() {
            ui.horizontal(|ui| {
                ui.label(format!("돌리기 {}°", fr.rot_of(ks[0])));
                if ui.button("⟲ 15°").clicked() {
                    self.rot_nudge(-anim::ROT_STEP);
                }
                if ui.button("⟳ 15°").clicked() {
                    self.rot_nudge(anim::ROT_STEP);
                }
                if ui.button("0°").clicked() {
                    self.rot_nudge(0.0);
                }
            });
        }
        ui.weak("캔버스에서 부위를 끌면 옮기고, 골격 선 끝을 끌면 돌려요. 관절(흰 점)을 끌면 축을 옮겨요.");
        if self.doc.rig.as_ref().is_some_and(|r| !r.joints.is_empty()) && ui.button("관절 자리 처음대로").clicked() {
            self.push_a();
            if let Some(r) = &mut self.doc.rig {
                r.joints.clear();
            }
            self.refresh_prep();
        }
    }

    fn face_ui(&mut self, ui: &mut egui::Ui) {
        let fr = self.cur_anim().frames[self.fi()].clone();
        ui.horizontal_wrapped(|ui| {
            ui.label("눈");
            for (v, t) in [
                (None, "그대로"),
                (Some("closed"), "감은 눈"),
                (Some("happy"), "웃는 눈"),
                (Some("wink"), "윙크"),
                (Some("sad"), "슬픈 눈"),
                (Some("angry"), "화난 눈"),
            ] {
                if ui.selectable_label(fr.eyes.as_deref() == v, t).clicked() {
                    let v = v.map(String::from);
                    self.edit_a(|me| me.cur_frame_mut().eyes = v);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("입");
            for (v, t) in [
                (None, "그대로"),
                (Some("open"), "벌린 입"),
                (Some("smile"), "웃는 입"),
                (Some("frown"), "삐죽 입"),
            ] {
                if ui.selectable_label(fr.mouth.as_deref() == v, t).clicked() {
                    let v = v.map(String::from);
                    self.edit_a(|me| me.cur_frame_mut().mouth = v);
                }
            }
        });
        let mut blush = fr.blush == Some(true);
        if ui.checkbox(&mut blush, "볼 터치").changed() {
            self.edit_a(|me| me.cur_frame_mut().blush = blush.then_some(true));
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("효과");
            if ui.selectable_label(fr.fx.is_none(), "없음").clicked() {
                self.edit_a(|me| me.cur_frame_mut().fx = None);
            }
            for (k, t) in anim::FX_KEYS {
                if ui.selectable_label(fr.fx.as_deref() == Some(k), t).clicked() {
                    self.edit_a(|me| me.cur_frame_mut().fx = Some(k.into()));
                }
            }
        });
        ui.separator();
        ui.weak("눈·입 색: 주색으로 칠해요");
        for (k, t) in [("fcol", "눈 색"), ("mcol", "입 색"), ("icol", "입 안 색"), ("bcol", "볼 색")] {
            ui.horizontal(|ui| {
                let cur = match k {
                    "fcol" => fr.fcol.clone(),
                    "mcol" => fr.mcol.clone(),
                    "icol" => fr.icol.clone(),
                    _ => fr.bcol.clone(),
                };
                let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                let c = cur.as_deref().and_then(color::unhex);
                match c {
                    Some(c) => {
                        ui.painter().rect_filled(r, 2.0, c32(c));
                    }
                    None => {
                        ui.painter()
                            .rect_stroke(r, 2.0, Stroke::new(1.0, Color32::GRAY), StrokeKind::Inside);
                    }
                }
                ui.label(t);
                if ui.small_button("주색으로").clicked() {
                    let h = color::hex(self.primary);
                    self.edit_a(|me| {
                        let f = me.cur_frame_mut();
                        let slot = match k {
                            "fcol" => &mut f.fcol,
                            "mcol" => &mut f.mcol,
                            "icol" => &mut f.icol,
                            _ => &mut f.bcol,
                        };
                        *slot = Some(h);
                    });
                }
                if cur.is_some() && ui.small_button("기본").clicked() {
                    self.edit_a(|me| {
                        let f = me.cur_frame_mut();
                        let slot = match k {
                            "fcol" => &mut f.fcol,
                            "mcol" => &mut f.mcol,
                            "icol" => &mut f.icol,
                            _ => &mut f.bcol,
                        };
                        *slot = None;
                    });
                }
            });
        }
        if fr.px.as_ref().is_some_and(|p| !p.d.is_empty()) && ui.button("이 장 손본 칸 지우기").clicked() {
            self.edit_a(|me| me.cur_frame_mut().px = None);
        }
    }

    fn alayer_ui(&mut self, ui: &mut egui::Ui) {
        let layers = self.cur_anim().layers();
        ui.weak("연필·지우개는 고른 레이어에 칠해요. 캐릭터는 이 장에만, '모든 장 공통'은 모든 장에 보여요.");
        let mut act: Option<Box<dyn FnOnce(&mut Self)>> = None;
        for (i, l) in layers.iter().enumerate().rev() {
            ui.horizontal(|ui| {
                let mut vis = l.vis;
                if ui.checkbox(&mut vis, "").changed() {
                    act = Some(Box::new(move |me: &mut Self| me.al_edit(|ls| ls[i].vis = vis)));
                }
                if ui.selectable_label(self.an.ly == l.id, &l.name).clicked() {
                    self.an.ly = l.id.clone();
                }
                if l.sh {
                    ui.weak("공통");
                }
                if l.id != "char" {
                    if ui.small_button(ic(Icon::Up)).on_hover_text("위로").clicked() && i + 1 < layers.len() {
                        act = Some(Box::new(move |me: &mut Self| me.al_edit(|ls| ls.swap(i, i + 1))));
                    }
                    if ui.small_button(ic(Icon::Down)).on_hover_text("아래로").clicked() && i > 0 {
                        act = Some(Box::new(move |me: &mut Self| me.al_edit(|ls| ls.swap(i, i - 1))));
                    }
                    if ui.small_button(ic(Icon::Close)).on_hover_text("레이어 지우기").clicked() {
                        act = Some(Box::new(move |me: &mut Self| {
                            let id = me.cur_anim().layers()[i].id.clone();
                            me.al_edit(|ls| {
                                ls.remove(i);
                            });
                            let a = &mut me.doc.anims[me.an.cur];
                            a.ly_d.remove(&id);
                            for f in &mut a.frames {
                                if let Some(m) = &mut f.ly {
                                    m.remove(&id);
                                }
                            }
                            me.an.ly = "char".into();
                        }));
                    }
                }
            });
        }
        if let Some(l) = layers.iter().find(|l| l.id == self.an.ly).cloned() {
            let i = layers.iter().position(|x| x.id == l.id).unwrap();
            let mut op = (l.op * 100.0).round() as i32;
            if ui.add(egui::Slider::new(&mut op, 0..=100).text("불투명도 %")).changed() {
                act = Some(Box::new(move |me: &mut Self| me.al_edit(|ls| ls[i].op = op as f64 / 100.0)));
            }
            if l.id != "char" {
                let mut sh = l.sh;
                if ui.checkbox(&mut sh, "모든 장 공통").changed() {
                    act = Some(Box::new(move |me: &mut Self| me.al_edit(|ls| ls[i].sh = sh)));
                }
                let mut name = l.name.clone();
                if ui.text_edit_singleline(&mut name).lost_focus() && name != l.name && !name.trim().is_empty() {
                    act = Some(Box::new(move |me: &mut Self| me.al_edit(|ls| ls[i].name = name)));
                }
                if !l.sh && ui.button("이 장 그림을 모든 장에 복사").clicked() {
                    let (lid, lname) = (l.id.clone(), l.name.clone());
                    act = Some(Box::new(move |me: &mut Self| {
                        let fi = me.fi();
                        me.edit_a(|me| {
                            let a = &mut me.doc.anims[me.an.cur];
                            let pd = a.frames[fi].ly.as_ref().and_then(|m| m.get(&lid)).cloned();
                            for (k, f) in a.frames.iter_mut().enumerate() {
                                if k == fi {
                                    continue;
                                }
                                match &pd {
                                    Some(p) => {
                                        f.ly.get_or_insert_with(BTreeMap::new).insert(lid.clone(), p.clone());
                                    }
                                    None => {
                                        if let Some(m) = &mut f.ly {
                                            m.remove(&lid);
                                            if m.is_empty() {
                                                f.ly = None;
                                            }
                                        }
                                    }
                                }
                            }
                        });
                        me.bump();
                        me.status = format!("이 장의 '{lname}' 그림을 모든 장에 넣었어요");
                    }));
                }
            }
        }
        // 모디파이어: 고른 동작 레이어(캐릭터 포함)에 걸어요
        if let Some(i) = layers.iter().position(|x| x.id == self.an.ly) {
            egui::CollapsingHeader::new("모디파이어 (비파괴)").id_salt("al-mods").default_open(!layers[i].mods.is_empty()).show(ui, |ui| {
                let mut mods = layers[i].mods.clone();
                ui.horizontal(|ui| {
                    if ui.button("+ 색 수정").clicked() {
                        mods.push(crate::layers::Modifier::color());
                    }
                    if ui.button("+ 외곽선").clicked() {
                        mods.push(crate::layers::Modifier::outline(self.primary));
                    }
                });
                super::layer_ui::mods_edit(ui, &mut mods, self.primary, false, "al");
                if mods != layers[i].mods {
                    let live = ui.ctx().input(|x| x.pointer.any_down());
                    act = Some(Box::new(move |me: &mut Self| {
                        // 막대를 끄는 동안은 기록을 한 번만 남겨요
                        if !(live && me.an.pushed_mods) {
                            me.push_a();
                        }
                        me.an.pushed_mods = live;
                        let a = &mut me.doc.anims[me.an.cur];
                        if a.layers.is_empty() {
                            a.layers = vec![ALayer::char()];
                        }
                        a.layers[i].mods = mods;
                        me.bump();
                    }));
                } else if !ui.ctx().input(|x| x.pointer.any_down()) {
                    self.an.pushed_mods = false;
                }
            });
        }
        self.vec_alayer_ui(ui);
        ui.horizontal(|ui| {
            if ui.button("색 조정…").on_hover_text("고른 레이어의 이 장(또는 모든 장) 색을 조정해요. 고른 곳이 있으면 그 안만").clicked() {
                act = Some(Box::new(|me: &mut Self| me.open_adjust()));
            }
            if ui.button("도트 크기…").on_hover_text("고른 곳·이 장·모든 장의 도트 크기를 자유롭게 바꿔요").clicked() {
                act = Some(Box::new(|me: &mut Self| me.open_dz(None)));
            }
        });
        ui.horizontal(|ui| {
            if ui.button("레이어 더하기(앞)").clicked() {
                act = Some(Box::new(|me: &mut Self| me.al_add(true)));
            }
            if ui.button("뒤에 더하기").clicked() {
                act = Some(Box::new(|me: &mut Self| me.al_add(false)));
            }
        });
        if let Some(f) = act {
            f(self);
        }
    }

    pub(super) fn al_edit(&mut self, f: impl FnOnce(&mut Vec<ALayer>)) {
        self.edit_a(|me| {
            let a = &mut me.doc.anims[me.an.cur];
            if a.layers.is_empty() {
                a.layers = vec![ALayer::char()];
            }
            f(&mut a.layers);
        });
    }

    fn al_add(&mut self, front: bool) {
        let a = self.cur_anim();
        let mut k = 1;
        while a.layers().iter().any(|l| l.id == format!("l{k}")) {
            k += 1;
        }
        let id = format!("l{k}");
        let l = ALayer {
            id: id.clone(),
            name: format!("레이어 {k}"),
            vis: true,
            op: 1.0,
            sh: false,
            mods: vec![],
            extra: Default::default(),
        };
        self.al_edit(|ls| {
            if front {
                ls.push(l);
            } else {
                ls.insert(0, l);
            }
        });
        self.an.ly = id;
        if self.an.tool == ATool::Pose {
            self.an.tool = ATool::Pen;
        }
    }

    fn anim_save_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("배율");
            for k in [1, 2, 4, 8] {
                ui.selectable_value(&mut self.an.k, k, format!("{k}×"));
            }
        });
        let a = self.cur_anim().clone();
        ui.weak(format!("'{}' · {}장 · {}ms", a.name, a.frames.len(), a.total_ms()));
        let base = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "dot".into());
        let nm = format!("{base}_{}", animio::safe_name(&a.id));
        let k = self.an.k;
        let kx = if k > 1 { format!("_x{k}") } else { String::new() };
        ui.horizontal_wrapped(|ui| {
            if ui.button("이 동작 GIF").clicked() {
                if let Some(p) = &self.an.prep {
                    let r = animio::gif_bytes(p, &a, k);
                    self.write_out(r, &format!("{nm}{kx}.gif"), "GIF", &["gif"]);
                }
            }
            if ui.button("가로 줄 PNG").clicked() {
                if let Some(p) = &self.an.prep {
                    let r = animio::strip_png(p, &a, k);
                    self.write_out(r, &format!("{nm}{kx}.png"), "PNG", &["png"]);
                }
            }
            if ui.button("동작 파일").clicked() {
                let t = animio::anim_file(&a, self.doc.w.max(self.doc.h));
                self.write_out(Ok(t.into_bytes()), &format!("{nm}.dotanim.json"), "동작 파일", &["json"]);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("모든 동작 따로 ZIP").clicked() {
                if let Some(p) = &self.an.prep {
                    let mut files = vec![];
                    let mut used = std::collections::HashSet::new();
                    let mut err = None;
                    for a in &self.doc.anims {
                        let mut b = animio::safe_name(&a.id);
                        let mut i = 2;
                        while used.contains(&b) {
                            b = format!("{}_{i}", animio::safe_name(&a.id));
                            i += 1;
                        }
                        used.insert(b.clone());
                        match (animio::gif_bytes(p, a, k), animio::strip_png(p, a, k)) {
                            (Ok(g), Ok(s)) => {
                                files.push((format!("{b}.gif"), g));
                                files.push((format!("{b}.png"), s));
                                files.push((
                                    format!("{b}.dotanim.json"),
                                    animio::anim_file(a, self.doc.w.max(self.doc.h)).into_bytes(),
                                ));
                            }
                            (Err(e), _) | (_, Err(e)) => err = Some(e),
                        }
                    }
                    let r = match err {
                        Some(e) => Err(e),
                        None => Ok(animio::make_zip(&files)),
                    };
                    self.write_out(r, &format!("{base}_anims.zip"), "ZIP", &["zip"]);
                }
            }
            if ui.button("동작 파일 불러오기…").clicked() {
                self.load_anim_file();
            }
        });
        ui.separator();
        ui.strong("스프라이트 시트(모든 동작)");
        ui.checkbox(&mut self.an.baked, "여백·위치·효과까지 구워 넣기");
        ui.horizontal(|ui| {
            for kk in [1, 4] {
                if ui.button(format!("시트 PNG {kk}×")).clicked() {
                    if let Some(p) = &self.an.prep {
                        let s = animio::sheet(p, &self.doc.anims, self.an.baked, &format!("{base}_sheet.png"));
                        let suffix = if kk > 1 { format!("_x{kk}") } else { String::new() };
                        self.write_out(animio::sheet_png(&s, kk), &format!("{base}_sheet{suffix}.png"), "PNG", &["png"]);
                    }
                }
            }
            if ui.button("시트 JSON").clicked() {
                if let Some(p) = &self.an.prep {
                    let s = animio::sheet(p, &self.doc.anims, self.an.baked, &format!("{base}_sheet.png"));
                    self.write_out(Ok(s.json.into_bytes()), &format!("{base}_sheet.json"), "JSON", &["json"]);
                }
            }
        });
    }

    fn write_out(&mut self, data: Result<Vec<u8>, String>, name: &str, kind: &str, ext: &[&str]) {
        let data = match data {
            Ok(d) => d,
            Err(e) => {
                self.status = format!("만들지 못했어요: {e}");
                return;
            }
        };
        if let Some(p) = rfd::FileDialog::new().set_file_name(name).add_filter(kind, ext).save_file() {
            match std::fs::write(&p, data) {
                Ok(_) => self.status = format!("저장했어요: {}", p.display()),
                Err(e) => self.status = format!("저장하지 못했어요: {e}"),
            }
        }
    }

    fn load_anim_file(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("동작 파일", &["json"]).pick_file() else {
            return;
        };
        let Ok(t) = std::fs::read_to_string(&p) else {
            self.status = "파일을 읽을 수 없어요".into();
            return;
        };
        let f: Result<anim::AnimFile, _> = serde_json::from_str(&t);
        let Ok(f) = f.map_err(|e| e.to_string()) else {
            self.status = "동작 파일이 아니에요".into();
            return;
        };
        if f.kind != "dot-anim" || f.anim.frames.is_empty() {
            self.status = "동작 파일이 아니에요".into();
            return;
        }
        self.edit_a(|me| {
            let mut a = f.anim;
            a.id = me.new_anim_id();
            let base: String = a.name.chars().take(13).collect();
            let mut name: String = a.name.chars().take(16).collect();
            let mut i = 2;
            while me.doc.anims.iter().any(|x| x.name == name) {
                name = format!("{base} {i}");
                i += 1;
            }
            a.name = name;
            for f in &mut a.frames {
                f.d = f.d.clamp(40, 2000);
            }
            me.doc.anims.push(a);
            me.an.cur = me.doc.anims.len() - 1;
            me.an.fi = 0;
        });
        self.status = format!("'{}' 동작을 불러왔어요", self.cur_anim().name);
    }

    /// 골격 되돌리기 기록(RIG…)도 같이 처리해요
    pub(super) fn restore_any(&mut self, s: &str) -> bool {
        if let Some(r) = s.strip_prefix("RIG") {
            if let Ok(rig) = serde_json::from_str::<Option<Rig>>(r) {
                self.doc.rig = rig;
                self.refresh_prep();
            }
            return true;
        }
        false
    }
}
