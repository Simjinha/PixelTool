//! 그리기 도구 추가분 화면: 색 바꾸기·색 줄이기 붓·문지르기·그라데이션, 선택 더 하기(넓히기·돌리기·저장 등),
//! 밝게/어둡게, 색 조정 창, 도트 크기 창, 팔레트 합치기, 보기 설정(격자 간격·안내선·참고 이미지), 단축키.

use super::*;
use super::anim_ui::Mode;
use crate::anim::ALayer;
use crate::edit::{self, Adj, PalSort, Smudge, ToneMode, Xf};
use std::collections::HashMap;
use std::sync::Arc;

const PINK: Color32 = Color32::from_rgba_premultiplied(160, 30, 95, 150);

/// 색 조정 창
pub(super) struct AdjSess {
    v: Adj,
    all: bool,
    targets: Vec<(usize, Arc<Vec<Px>>)>,
    mask: Option<Vec<bool>>,
    pushed: bool,
    /// 애니메이션 화면: 고를 레이어와 장마다 (장, 원래 그림, 캐릭터 바탕)
    an: Option<AnimTg>,
}

pub(super) struct AnimTg {
    l: ALayer,
    snap: Vec<(usize, Vec<Px>, Option<Vec<Px>>)>,
    sel0: Option<Vec<bool>>,
}

/// 도트 크기 창
pub(super) struct DzSess {
    /// 0 고른 곳, 1 이 레이어, 2 모든 레이어
    tg: u8,
    targets: Vec<(usize, Arc<Vec<Px>>)>,
    mask: Option<Vec<bool>>,
    sel0: Option<Selection>,
    bx: (i32, i32, usize, usize),
    dk: Option<u32>,
    w: usize,
    h: usize,
    line: bool,
    lock: bool,
    an: Option<AnimTg>,
}

/// 팔레트 합치기
pub(super) struct PalMerge {
    sel: Vec<u32>,
    rep: Option<u32>,
    sort: PalSort,
    tol: i32,
    pub open: bool,
    /// (쓴 색, 합친 그림)
    pub cache: Option<(Vec<(u32, usize)>, Vec<Px>)>,
}
impl Default for PalMerge {
    fn default() -> Self {
        Self {
            sel: vec![],
            rep: None,
            sort: PalSort::Lum,
            tol: 6,
            open: false,
            cache: None,
        }
    }
}

fn sw(ui: &mut egui::Ui, c: Px, picked: bool, rep: bool, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 2.0, c32(c));
    let st = if rep {
        Stroke::new(2.0, Color32::from_rgb(255, 210, 60))
    } else if picked {
        Stroke::new(2.0, Color32::WHITE)
    } else {
        Stroke::new(1.0, Color32::from_gray(70))
    };
    p.rect_stroke(r, 2.0, st, StrokeKind::Inside);
    resp.on_hover_text(tip)
}

impl DotApp {
    // ---------- 단축키 ----------
    pub(super) fn tool_key(&self, t: Tool) -> Key {
        let id = format!("{t:?}");
        self.prefs
            .keys
            .iter()
            .find(|(n, _)| *n == id)
            .and_then(|(_, k)| Key::from_name(k))
            .unwrap_or(t.key())
    }

    pub(super) fn keys_dialog(&mut self, ctx: &egui::Context, wait: &mut Option<Tool>) -> bool {
        let mut close = false;
        if let Some(t) = *wait {
            let got = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key { key, pressed: true, .. } => Some(*key),
                    _ => None,
                })
            });
            if let Some(k) = got {
                if k == Key::Escape {
                    *wait = None;
                } else if !k.name().chars().all(|c| c.is_ascii_uppercase()) || k.name().len() != 1 {
                    self.status = "알파벳 한 글자만 쓸 수 있어요".into();
                } else if k == Key::X {
                    self.status = "X는 주색·보조색 바꾸기라 못 써요".into();
                } else {
                    let mine = self.tool_key(t);
                    if let Some(o) = Tool::ALL.into_iter().find(|o| *o != t && self.tool_key(*o) == k) {
                        self.set_key(o, mine);
                        self.status = format!("{}와 키를 바꿨어요", o.name());
                    }
                    self.set_key(t, k);
                    self.prefs.save();
                    *wait = None;
                }
            }
        }
        egui::Window::new("단축키")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.weak("바꿀 도구의 키를 누른 뒤 알파벳 키를 눌러요. 이미 쓰는 키면 서로 바꿔요.");
                egui::Grid::new("keys").striped(true).show(ui, |ui| {
                    for t in Tool::ALL {
                        ui.horizontal(|ui| {
                            icons::show(ui, t.icon());
                            ui.label(t.name());
                        });
                        let txt = if *wait == Some(t) {
                            "키를 누르세요…".to_string()
                        } else {
                            self.tool_key(t).name().to_string()
                        };
                        if ui.button(txt).clicked() {
                            *wait = Some(t);
                        }
                        ui.end_row();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("처음대로").clicked() {
                        self.prefs.keys.clear();
                        self.prefs.save();
                    }
                    if ui.button("닫기").clicked() {
                        close = true;
                    }
                });
            });
        close
    }

    fn set_key(&mut self, t: Tool, k: Key) {
        let id = format!("{t:?}");
        self.prefs.keys.retain(|(n, _)| *n != id);
        if k != t.key() {
            self.prefs.keys.push((id, k.name().to_string()));
        }
    }

    // ---------- 보기 설정 ----------
    fn size_key(&self) -> String {
        format!("{}x{}", self.doc.w, self.doc.h)
    }
    fn guides(&self) -> Vec<(bool, usize)> {
        self.prefs.guides.get(&self.size_key()).cloned().unwrap_or_default()
    }

    /// 안내선 붙이기: 직선·사각형·원·선택·그라데이션의 끝점이 1칸 안의 안내선 쪽 칸으로 붙어요.
    pub(super) fn snap_cell(&self, c: (i32, i32)) -> (i32, i32) {
        if !self.prefs.snap || !matches!(self.tool, Tool::Line | Tool::Rect | Tool::Ellipse | Tool::Select | Tool::Grad) {
            return c;
        }
        let (mut x, mut y) = c;
        for (v, p) in self.guides() {
            let p = p as i32;
            if v {
                if (x - p).abs() <= 1 {
                    x = if x < p { p - 1 } else { p };
                }
            } else if (y - p).abs() <= 1 {
                y = if y < p { p - 1 } else { p };
            }
        }
        (x.clamp(0, self.doc.w as i32 - 1), y.clamp(0, self.doc.h as i32 - 1))
    }

    pub(super) fn ensure_ref(&mut self, ctx: &egui::Context) {
        let p = self.prefs.ref_path.clone();
        if p.is_empty() {
            self.ref_tex = None;
            return;
        }
        if self.ref_tex.as_ref().is_some_and(|(q, _)| *q == p) {
            return;
        }
        match doc::load_src(std::path::Path::new(&p)) {
            Ok(src) => {
                let img = egui::ColorImage::from_rgba_unmultiplied([src.w, src.h], &src.data);
                self.ref_tex = Some((p, ctx.load_texture("ref", img, TextureOptions::LINEAR)));
            }
            Err(e) => {
                self.status = format!("참고 이미지를 못 열었어요: {e}");
                self.prefs.ref_path.clear();
                self.ref_tex = None;
            }
        }
    }

    pub(super) fn draw_ref(&self, painter: &egui::Painter, crect: Rect) {
        if !self.prefs.ref_on {
            return;
        }
        let Some((_, t)) = &self.ref_tex else { return };
        let [iw, ih] = t.resolution().map(|v| v as f32);
        let s = (crect.width() / iw).min(crect.height() / ih);
        let r = Rect::from_center_size(crect.center(), Vec2::new(iw * s, ih * s));
        let a = (self.prefs.ref_opacity as f32 / 100.0 * 255.0) as u8;
        painter.image(
            t.id(),
            r,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_white_alpha(a),
        );
    }

    pub(super) fn view_dialog(&mut self, ctx: &egui::Context, o_vert: &mut bool, p: &mut usize) -> bool {
        let mut close = false;
        let mut save = false;
        egui::Window::new("보기 설정")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("굵은 격자 간격");
                    for (v, t) in [(2, "2칸"), (4, "4칸"), (8, "8칸"), (16, "16칸"), (0, "없음")] {
                        save |= ui.selectable_value(&mut self.prefs.grid_step, v, t).changed();
                    }
                });
                ui.separator();
                ui.strong("안내선");
                save |= ui
                    .checkbox(
                        &mut self.prefs.snap,
                        "붙이기 (직선·사각형·원·선택·그라데이션 끝점이 안내선에 붙어요)",
                    )
                    .changed();
                let key = self.size_key();
                ui.horizontal(|ui| {
                    ui.selectable_value(o_vert, true, "세로줄");
                    ui.selectable_value(o_vert, false, "가로줄");
                    let max = if *o_vert { self.doc.w } else { self.doc.h };
                    ui.add(egui::DragValue::new(p).range(0..=max));
                    if ui.button("넣기").clicked() {
                        let g = self.prefs.guides.entry(key.clone()).or_default();
                        if !g.contains(&(*o_vert, *p)) {
                            g.push((*o_vert, *p));
                        }
                        save = true;
                    }
                    if ui.button("가운데 십자").clicked() {
                        let (w, h) = (self.doc.w / 2, self.doc.h / 2);
                        let g = self.prefs.guides.entry(key.clone()).or_default();
                        for e in [(true, w), (false, h)] {
                            if !g.contains(&e) {
                                g.push(e);
                            }
                        }
                        save = true;
                    }
                    if ui.button("모두 지우기").clicked() {
                        self.prefs.guides.remove(&key);
                        save = true;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    let g = self.guides();
                    if g.is_empty() {
                        ui.weak("이 크기에 안내선이 없어요");
                    }
                    for (k, (v, p)) in g.iter().enumerate() {
                        if ui.small_button(format!("{} {} ✕", if *v { "세로" } else { "가로" }, p)).clicked() {
                            if let Some(l) = self.prefs.guides.get_mut(&key) {
                                l.remove(k);
                            }
                            save = true;
                        }
                    }
                });
                ui.separator();
                ui.strong("참고 이미지");
                ui.horizontal(|ui| {
                    if ui.button("이미지 고르기…").clicked() {
                        if let Some(f) = rfd::FileDialog::new()
                            .add_filter("이미지", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
                            .pick_file()
                        {
                            self.prefs.ref_path = f.to_string_lossy().into_owned();
                            self.prefs.ref_on = true;
                            save = true;
                        }
                    }
                    if ui
                        .add_enabled(!self.prefs.ref_path.is_empty(), egui::Button::new("치우기"))
                        .clicked()
                    {
                        self.prefs.ref_path.clear();
                        save = true;
                    }
                    ui.weak(if self.prefs.ref_path.is_empty() {
                        "아직 없어요"
                    } else {
                        "깔린 이미지 있음"
                    });
                });
                save |= ui.checkbox(&mut self.prefs.ref_on, "보이기").changed();
                save |= ui
                    .add(egui::Slider::new(&mut self.prefs.ref_opacity, 5..=100).text("진하기 %"))
                    .changed();
                ui.horizontal(|ui| {
                    save |= ui.selectable_value(&mut self.prefs.ref_under, false, "그림 위에").changed();
                    save |= ui.selectable_value(&mut self.prefs.ref_under, true, "그림 아래에").changed();
                });
                ui.separator();
                if ui.button("닫기").clicked() {
                    close = true;
                }
            });
        if save {
            self.prefs.save();
        }
        close
    }

    // ---------- 캔버스 위 표시 ----------
    pub(super) fn draw_overlays(&mut self, painter: &egui::Painter, origin: Pos2, vis: [i32; 4], _mods: &egui::Modifiers) {
        let z = self.zoom;
        let (w, h) = (self.doc.w, self.doc.h);
        let cell = move |x: i32, y: i32| Rect::from_min_size(origin + Vec2::new(x as f32, y as f32) * z, Vec2::splat(z));
        let [vx0, vy0, vx1, vy1] = vis;
        let paint_mask = |m: &[bool], col: Color32| {
            for y in vy0.max(0)..vy1.min(h as i32) {
                for x in vx0.max(0)..vx1.min(w as i32) {
                    if m[y as usize * w + x as usize] {
                        painter.rect_filled(cell(x, y), 0.0, col);
                    }
                }
            }
        };
        // 안내선
        for (v, p) in self.guides() {
            let col = Color32::from_rgba_unmultiplied(0, 170, 255, 230);
            let s = Stroke::new(2.0, col);
            if v {
                let x = origin.x + p as f32 * z;
                painter.line_segment([Pos2::new(x, origin.y), Pos2::new(x, origin.y + h as f32 * z)], s);
            } else {
                let y = origin.y + p as f32 * z;
                painter.line_segment([Pos2::new(origin.x, y), Pos2::new(origin.x + w as f32 * z, y)], s);
            }
        }
        match &self.drag {
            Some(Drag::Reduce { mask, .. }) => paint_mask(mask, PINK),
            Some(Drag::Grad { a, b }) => {
                let (pa, pb) = (cell(a.0, a.1).center(), cell(b.0, b.1).center());
                painter.line_segment([pa, pb], Stroke::new(3.0, Color32::WHITE));
                painter.line_segment([pa, pb], Stroke::new(1.5, Color32::from_rgb(212, 20, 90)));
                if self.prefs.grad_shape == "rad" {
                    painter.circle_stroke(pa, pa.distance(pb), Stroke::new(1.5, Color32::from_rgb(212, 20, 90)));
                }
            }
            None => {
                // 색 바꾸기: 바뀔 칸 미리 보기
                if self.tool == Tool::Swap {
                    let n = self.doc.undo.len() + self.doc.redo.len();
                    match self.hover.filter(|(x, y)| self.doc.idx(*x, *y).is_some()) {
                        Some(hc) => {
                            if self.swap_hover.as_ref().is_none_or(|(c, k, _)| *c != hc || *k != n) {
                                let m = self.swap_plan(hc.0, hc.1).map(|(_, m)| m).unwrap_or_default();
                                self.swap_hover = Some((hc, n, m));
                            }
                        }
                        None => self.swap_hover = None,
                    }
                    if let Some((_, _, m)) = &self.swap_hover {
                        if !m.is_empty() {
                            paint_mask(m, PINK);
                        }
                    }
                }
                // 붓 자국: 색 줄이기·문지르기
                if let Some((hx, hy)) = self.hover {
                    let f = match self.tool {
                        Tool::Reduce => Some((edit::foot(self.prefs.reduce_size, 1), PINK)),
                        Tool::Smudge => Some((edit::foot(self.prefs.smudge_size, 2), Color32::from_white_alpha(90))),
                        _ => None,
                    };
                    if let Some((f, col)) = f {
                        for (dx, dy) in f {
                            painter.rect_filled(cell(hx + dx, hy + dy), 0.0, col);
                        }
                        let s = self.prefs.reduce_size.max(self.prefs.smudge_size);
                        let s = if self.tool == Tool::Reduce {
                            self.prefs.reduce_size
                        } else {
                            self.prefs.smudge_size.min(s)
                        };
                        let o = (s - 1) >> 1;
                        let r = Rect::from_min_max(cell(hx - o, hy - o).min, cell(hx - o + s - 1, hy - o + s - 1).max);
                        painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::WHITE), StrokeKind::Outside);
                    }
                }
            }
            _ => {}
        }
        // 팔레트 합치기: 바뀔 색 미리 보기
        if self.pm.open && self.pm.sel.len() > 1 {
            self.pm_ensure();
            let moved: std::collections::HashSet<u32> = self.pm.sel.iter().filter(|k| Some(**k) != self.pm.rep).copied().collect();
            if let Some((_, comp)) = &self.pm.cache {
                let m: Vec<bool> = comp.iter().map(|p| p[3] != 0 && moved.contains(&edit::key(*p))).collect();
                paint_mask(&m, PINK);
            }
        }
    }

    // ---------- 색 바꾸기 ----------
    /// (바꿀 색, 바뀔 칸 미리 보기)
    fn swap_plan(&self, x: i32, y: i32) -> Option<(Px, Vec<bool>)> {
        let i = self.doc.idx(x, y)?;
        let all = self.prefs.swap_all;
        let p = if all {
            self.doc.composite_without_outline()
        } else {
            self.doc.layer().px.to_vec()
        };
        if p[i][3] == 0 {
            return None;
        }
        let sel = self.doc.sel_mask();
        let m = edit::swap_match(&p, p[i], self.prefs.swap_tol, sel.as_deref());
        Some((p[i], m))
    }

    pub(super) fn swap_at(&mut self, x: i32, y: i32) {
        self.doc.commit_floating();
        self.swap_hover = None;
        let Some((t, _)) = self.swap_plan(x, y) else {
            self.status = if self.prefs.swap_all {
                "빈 칸이에요. 색이 있는 칸을 눌러요"
            } else {
                "고른 레이어의 이 칸은 비어 있어요"
            }
            .into();
            return;
        };
        let cur = self.primary;
        if t[..3] == cur[..3] {
            self.status = "바꿀 색과 주색이 같아요. 주색을 먼저 골라요".into();
            return;
        }
        let mut sc = edit::SwapColor::new(t, cur, self.prefs.swap_keep);
        let sel = self.doc.sel_mask();
        let tol = self.prefs.swap_tol;
        let lis = if self.prefs.swap_all {
            self.doc.paint_layers()
        } else {
            vec![self.doc.active]
        };
        self.doc.checkpoint("색 바꾸기");
        let mut n = 0;
        for li in lis {
            let a = self.doc.layers[li].px.clone();
            let m = edit::swap_match(&a, t, tol, sel.as_deref());
            let b: Vec<Px> = a.iter().zip(m.iter()).map(|(p, on)| if *on { sc.get(*p) } else { *p }).collect();
            n += self.doc.write_layer(li, b);
        }
        if n == 0 {
            self.doc.drop_checkpoint();
            self.status = "바뀐 칸이 없어요".into();
        } else {
            self.status = format!("{n}칸을 {}(으)로 바꿨어요. 되돌리기(Ctrl+Z)로 취소해요", color::hex(cur));
        }
    }

    // ---------- 색 줄이기 붓 ----------
    pub(super) fn reduce_mark(&self, mask: &mut [bool], p: (i32, i32)) {
        for (dx, dy) in edit::foot(self.prefs.reduce_size, 1) {
            if let Some(i) = self.doc.idx(p.0 + dx, p.1 + dy) {
                if self.doc.in_sel(i) {
                    mask[i] = true;
                }
            }
        }
    }

    pub(super) fn reduce_apply(&mut self, mask: &[bool]) {
        if !mask.iter().any(|v| *v) {
            return;
        }
        let li = self.doc.active;
        let (b, from, to) = edit::reduce_in(&self.doc.layers[li].px, mask, self.prefs.reduce_tol);
        self.doc.checkpoint("색 줄이기");
        let n = self.doc.write_layer(li, b);
        if n == 0 {
            self.doc.drop_checkpoint();
            self.status = if from > 0 {
                format!("색 {from}개가 서로 달라서 합칠 게 없어요. 비슷한 정도를 올려 봐요")
            } else {
                "색이 있는 칸이 없어요".into()
            };
        } else {
            self.status = format!("색 {from}개 → {to}개 ({n}칸 바뀜)");
        }
    }

    // ---------- 문지르기 ----------
    pub(super) fn smudge_begin(&mut self, cell: (i32, i32)) {
        self.doc.commit_floating();
        self.doc.checkpoint("문지르기");
        let a = self.doc.composite_without_outline();
        let mut st = Box::new(Smudge::new(a, self.prefs.smudge_size, self.prefs.smudge_str, self.prefs.smudge_pal));
        self.smudge_step(&mut st, cell, true);
        self.drag = Some(Drag::Smudge { st, last: cell });
    }

    pub(super) fn smudge_step(&mut self, st: &mut Smudge, p: (i32, i32), first: bool) {
        let (w, h) = (self.doc.w, self.doc.h);
        let sel = self.doc.sel_mask();
        let out = st.step(p.0, p.1, first, w, h, &|i| sel.as_ref().is_none_or(|s| s[i]));
        for (i, c) in out {
            self.doc.put((i % w) as i32, (i / w) as i32, c);
        }
    }

    // ---------- 그라데이션 ----------
    pub(super) fn grad_apply(&mut self, a: (i32, i32), b: (i32, i32)) {
        let (w, h) = (self.doc.w, self.doc.h);
        let li = self.doc.active;
        let m = match self.doc.sel_mask() {
            Some(m) => m,
            None => {
                let Some(i) = self.doc.idx(a.0, a.1) else { return };
                edit::same_area(&self.doc.layers[li].px, w, h, i % w, i / w)
            }
        };
        let cols = edit::grad_colors(self.primary, self.secondary, self.prefs.grad_steps.clamp(2, 12));
        let fill = edit::grad_fill(&m, w, a, b, &cols, self.prefs.grad_shape == "rad", self.prefs.grad_dither);
        let mut px = self.doc.layers[li].px.to_vec();
        let lock = self.doc.layers[li].alpha_lock;
        for (i, c) in fill {
            if lock && px[i][3] == 0 {
                continue;
            }
            px[i] = c;
        }
        self.doc.checkpoint("그라데이션");
        if self.doc.write_layer(li, px) == 0 {
            self.doc.drop_checkpoint();
            self.status = "칠할 칸이 없어요".into();
        }
    }

    // ---------- 도구 옵션 ----------
    pub(super) fn tool_opts(&mut self, ui: &mut egui::Ui) {
        let mut save = false;
        let p = &mut self.prefs;
        match self.tool {
            Tool::Swap => {
                save |= ui
                    .add(egui::Slider::new(&mut p.swap_tol, 0..=120).step_by(5.0).text("비슷한 정도"))
                    .changed();
                if p.swap_tol == 0 {
                    ui.weak("(똑같은 색만)");
                }
                save |= ui.checkbox(&mut p.swap_keep, "명암 차이 살리기").changed();
                save |= ui.checkbox(&mut p.swap_all, "모든 레이어").changed();
                ui.weak("누른 칸 색과 비슷한 칸을 주색으로 바꿔요(분홍 = 바뀔 칸)");
                if save {
                    self.swap_hover = None;
                }
            }
            Tool::Reduce => {
                ui.label("붓 크기");
                for s in [1, 3, 5, 9] {
                    save |= ui.selectable_value(&mut p.reduce_size, s, s.to_string()).changed();
                }
                save |= ui.add(egui::Slider::new(&mut p.reduce_tol, 1..=30).text("비슷한 정도")).changed();
                ui.weak("문지른 곳(분홍)의 비슷한 색을 손을 뗄 때 합쳐요");
            }
            Tool::Smudge => {
                ui.label("붓 크기");
                for s in [1, 3, 5] {
                    save |= ui.selectable_value(&mut p.smudge_size, s, s.to_string()).changed();
                }
                save |= ui.add(egui::Slider::new(&mut p.smudge_str, 10..=100).text("세기 %")).changed();
                save |= ui.checkbox(&mut p.smudge_pal, "그림에 있는 색만(바둑 무늬로 섞기)").changed();
            }
            Tool::Grad => {
                save |= ui.selectable_value(&mut p.grad_shape, "lin".into(), "선형").changed();
                save |= ui.selectable_value(&mut p.grad_shape, "rad".into(), "원형").changed();
                save |= ui.add(egui::Slider::new(&mut p.grad_steps, 2..=12).text("단계")).changed();
                save |= ui.checkbox(&mut p.grad_dither, "바둑판 섞기").changed();
                for c in edit::grad_colors(self.primary, self.secondary, p.grad_steps) {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(r, 0.0, c32(c));
                }
                ui.weak("주색 → 보조색. 선택한 곳, 없으면 누른 칸과 같은 색으로 이어진 곳");
            }
            _ => {}
        }
        if save {
            self.prefs.save();
        }
    }

    // ---------- 선택 메뉴 ----------
    pub(super) fn sel_menu_items(&mut self, ui: &mut egui::Ui) {
        let has = self.doc.sel.is_some() || self.doc.floating.is_some();
        ui.add_enabled_ui(has, |ui| {
            ui.horizontal(|ui| {
                if ui.button("1칸 넓히기").clicked() {
                    self.grow_sel(1);
                }
                if ui.button("1칸 줄이기").clicked() {
                    self.grow_sel(-1);
                }
            });
            ui.menu_button("돌리기·크기·기울이기", |ui| {
                for xf in [Xf::RotR, Xf::RotL, Xf::Rot180, Xf::Up2, Xf::Down2, Xf::SkewR, Xf::SkewL] {
                    if ui.button(xf.label()).clicked() {
                        self.xform_sel(xf);
                    }
                }
            });
            if ui.button("선택 밖 지우기(모든 레이어)").clicked() {
                self.crop_out();
            }
            ui.separator();
            if ui.button("색 줄이기").clicked() {
                self.doc.commit_floating();
                if let Some(m) = self.doc.sel_mask() {
                    self.reduce_apply(&m);
                }
            }
            ui.horizontal(|ui| {
                if ui.button("어둡게").clicked() {
                    self.tone_apply(-1);
                }
                if ui.button("밝게").clicked() {
                    self.tone_apply(1);
                }
            });
            ui.menu_button("밝게·어둡게 설정", |ui| self.tone_opts(ui));
            if ui.button("색 조정…").clicked() {
                self.open_adjust();
            }
            if ui.button("도트 크기…").clicked() {
                self.open_dz(Some(0));
            }
            ui.separator();
            if ui.button("선택 저장").clicked() {
                self.save_sel();
            }
        });
        let key = self.size_key();
        let list = self.prefs.sel_saved.get(&key).cloned().unwrap_or_default();
        let mut del = None;
        for (i, s) in list.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.button(format!("저장한 선택 {} ({}칸)", i + 1, s.len())).clicked() {
                    let mut m = vec![false; self.doc.w * self.doc.h];
                    for k in s {
                        if let Some(v) = m.get_mut(*k as usize) {
                            *v = true;
                        }
                    }
                    self.doc.deselect();
                    self.doc.sel = Selection::from_mask(m, self.doc.w);
                    if !self.tool.is_sel() {
                        self.tool = Tool::Select;
                    }
                    self.status = format!("저장한 선택 {}을 불러왔어요", i + 1);
                }
                if ui.small_button(ic(Icon::Close)).clicked() {
                    del = Some(i);
                }
            });
        }
        if let Some(i) = del {
            if let Some(l) = self.prefs.sel_saved.get_mut(&key) {
                l.remove(i);
            }
            self.prefs.save();
        }
    }

    fn grow_sel(&mut self, k: i32) {
        self.doc.commit_floating();
        let Some(m) = self.doc.sel_mask() else { return };
        let g = edit::grow(&m, self.doc.w, self.doc.h, k);
        self.doc.sel = Selection::from_mask(g, self.doc.w);
        self.doc.changed = true;
        if self.doc.sel.is_none() {
            self.status = "고른 칸이 없어졌어요".into();
        }
    }

    fn xform_sel(&mut self, xf: Xf) {
        if !self.doc.lift() {
            return;
        }
        if let Some(l) = self.doc.undo.last_mut() {
            l.label = xf.label().into();
        }
        let Some(f) = self.doc.floating.clone() else { return };
        let Some((px, nw, nh)) = edit::xform(&f.px, f.w, f.h, xf, self.doc.w.max(self.doc.h)) else {
            self.status = "더는 바꿀 수 없어요".into();
            return;
        };
        let nf = Floating {
            x: f.x + (f.w as i32 - nw as i32).div_euclid(2),
            y: f.y + (f.h as i32 - nh as i32).div_euclid(2),
            w: nw,
            h: nh,
            px,
        };
        self.doc.set_floating(nf);
        self.status = format!("{}. Enter로 내려놓아요", xf.label());
    }

    fn crop_out(&mut self) {
        self.doc.commit_floating();
        let Some(m) = self.doc.sel_mask() else { return };
        self.doc.checkpoint("선택 밖 지우기");
        let mut n = 0;
        for li in self.doc.paint_layers() {
            let mut b = self.doc.layers[li].px.to_vec();
            for (i, p) in b.iter_mut().enumerate() {
                if !m[i] {
                    *p = CLEAR;
                }
            }
            n += self.doc.write_layer(li, b);
        }
        if n == 0 {
            self.doc.drop_checkpoint();
            self.status = "지울 칸이 없어요".into();
        } else {
            self.status = format!("고른 곳 밖 {n}칸을 지웠어요");
        }
    }

    fn save_sel(&mut self) {
        self.doc.commit_floating();
        let Some(m) = self.doc.sel_mask() else { return };
        let v: Vec<u32> = m.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i as u32).collect();
        let key = self.size_key();
        let l = self.prefs.sel_saved.entry(key).or_default();
        l.push(v);
        if l.len() > 6 {
            l.remove(0);
        }
        let n = l.len();
        self.prefs.save();
        self.status = format!("선택을 저장했어요 ({n}번)");
    }

    // ---------- 밝게·어둡게 ----------
    fn tone_opts(&mut self, ui: &mut egui::Ui) {
        let mut save = false;
        let p = &mut self.prefs;
        ui.horizontal(|ui| {
            ui.label("세기");
            for s in 1..=5 {
                save |= ui.selectable_value(&mut p.tone_str, s, s.to_string()).changed();
            }
        });
        ui.horizontal(|ui| {
            for (m, t) in [("natural", "자연스럽게"), ("keep", "색 그대로"), ("soft", "차분하게")] {
                save |= ui.selectable_value(&mut p.tone_mode, m.into(), t).changed();
            }
        });
        save |= ui.checkbox(&mut p.tone_pal, "그림에 있는 색 중에서 고르기").changed();
        if save {
            self.prefs.save();
        }
        // 미리 보기: 고른 곳에서 많이 쓴 색 6개
        if let Some(m) = self.doc.sel_mask() {
            let cols: Vec<u32> = edit::count_colors(&self.doc.layer().px, Some(&m))
                .into_iter()
                .take(6)
                .map(|e| e.0)
                .collect();
            if cols.is_empty() {
                return;
            }
            let (st, mode) = (self.prefs.tone_str, ToneMode::from_str(&self.prefs.tone_mode));
            let pal = self.prefs.tone_pal.then(|| edit::pal_of(&self.doc.composite()));
            let dk = edit::tone_map(&cols, -1, st, mode, pal.as_deref());
            let lt = edit::tone_map(&cols, 1, st, mode, pal.as_deref());
            for (name, mp) in [("어둡게", Some(&dk)), ("원래", None), ("밝게", Some(&lt))] {
                ui.horizontal(|ui| {
                    ui.add_sized([40.0, 16.0], egui::Label::new(name));
                    for k in &cols {
                        let c = mp.map_or(edit::unkey(*k), |m| m[k]);
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        ui.painter().rect_filled(r, 2.0, c32(c));
                    }
                });
            }
        }
    }

    fn tone_apply(&mut self, dir: i32) {
        self.doc.commit_floating();
        let Some(m) = self.doc.sel_mask() else { return };
        let li = self.doc.active;
        let a = self.doc.layers[li].px.clone();
        let cols: Vec<u32> = edit::count_colors(&a, Some(&m)).into_iter().map(|e| e.0).collect();
        let pal = self.prefs.tone_pal.then(|| edit::pal_of(&self.doc.composite()));
        let mp = edit::tone_map(
            &cols,
            dir,
            self.prefs.tone_str,
            ToneMode::from_str(&self.prefs.tone_mode),
            pal.as_deref(),
        );
        let b: Vec<Px> = a
            .iter()
            .enumerate()
            .map(|(i, p)| match (m[i] && p[3] != 0).then(|| mp.get(&edit::key(*p))).flatten() {
                Some(c) => [c[0], c[1], c[2], p[3]],
                None => *p,
            })
            .collect();
        self.doc.checkpoint(if dir < 0 { "어둡게" } else { "밝게" });
        if self.doc.write_layer(li, b) == 0 {
            self.doc.drop_checkpoint();
            self.status = if self.prefs.tone_pal {
                format!("그림에 더 {} 색이 없어요", if dir < 0 { "어두운" } else { "밝은" })
            } else {
                "바뀐 칸이 없어요".into()
            };
        }
    }

    pub(super) fn close_tool_windows(&mut self) {
        self.adj_cancel();
        self.dz_cancel();
    }

    // ---------- 색 조정 창 ----------
    pub(super) fn open_adjust(&mut self) {
        self.adj_cancel();
        if self.an.mode == Mode::Anim {
            if !self.anim_fx_ok("색 조정 대신 선 색을 바꿔요") {
                return;
            }
        } else {
            self.doc.commit_floating();
        }
        self.adj = Some(self.adj_start(false));
    }

    /// 애니메이션 화면에서 색 조정·도트 크기를 쓸 수 있는지
    fn anim_fx_ok(&mut self, vec_msg: &str) -> bool {
        if self.doc.anims.is_empty() || self.an.prep.is_none() {
            self.status = "먼저 동작을 만들어요".into();
            return false;
        }
        if self.ap_layer().is_vec() {
            self.status = format!("벡터 레이어는 {vec_msg}");
            return false;
        }
        self.an.playing = false;
        true
    }

    /// 애니메이션: 이 장(또는 모든 장, 같이 쓰는 레이어는 제외)의 그림을 받아 두고 되돌리기 기록을 남겨요
    fn anim_tg(&mut self, all: bool) -> AnimTg {
        let l = self.ap_layer();
        let frs: Vec<usize> = if all && !l.sh { (0..self.cur_anim().frames.len()).collect() } else { vec![self.fi()] };
        let snap = frs.into_iter().filter_map(|f| self.ap_get(f, &l).map(|(a, p0)| (f, a, p0))).collect();
        self.push_a();
        AnimTg { l, snap, sel0: self.ap.sel.clone() }
    }

    fn anim_tg_cancel(&mut self, t: AnimTg) {
        self.undo_a(false);
        self.an.redo.pop();
        self.ap.sel = t.sel0;
    }

    fn adj_start(&mut self, all: bool) -> AdjSess {
        if self.an.mode == Mode::Anim {
            let t = self.anim_tg(all);
            return AdjSess { v: Adj::default(), all, targets: vec![], mask: self.ap.sel.clone(), pushed: true, an: Some(t) };
        }
        let lis = if all { self.doc.paint_layers() } else { vec![self.doc.active] };
        AdjSess {
            v: Adj::default(),
            all,
            targets: lis.into_iter().map(|i| (i, self.doc.layers[i].px.clone())).collect(),
            mask: self.doc.sel_mask(),
            pushed: false,
            an: None,
        }
    }

    fn adj_cancel(&mut self) {
        if let Some(mut a) = self.adj.take() {
            if let Some(t) = a.an.take() {
                self.anim_tg_cancel(t);
                return;
            }
            for (li, px) in a.targets {
                if li < self.doc.layers.len() {
                    self.doc.layers[li].px = px;
                }
            }
            if a.pushed {
                self.doc.drop_checkpoint();
            }
            self.doc.changed = true;
            self.doc.outline_dirty = true;
        }
    }

    fn adj_preview(&mut self) {
        let Some(a) = &mut self.adj else { return };
        if let Some(t) = &a.an {
            let l = t.l.clone();
            let res: Vec<(usize, Vec<Px>, Option<Vec<Px>>)> =
                t.snap.iter().map(|(f, aa, p0)| (*f, edit::adj_apply(aa, a.mask.as_deref(), &a.v, &|_| false), p0.clone())).collect();
            for (f, b, p0) in res {
                self.ap_put(f, &l, &b, p0.as_deref());
            }
            return;
        }
        if !a.pushed {
            a.pushed = true;
            // 되돌리기 기록은 원래 그림 기준으로 남겨요
            for (li, px) in &a.targets {
                self.doc.layers[*li].px = px.clone();
            }
            self.doc.checkpoint("색 조정");
        }
        let a = self.adj.as_ref().unwrap();
        let prot = &self.doc.protect;
        let res: Vec<(usize, Vec<Px>)> = a
            .targets
            .iter()
            .map(|(li, px)| (*li, edit::adj_apply(px, a.mask.as_deref(), &a.v, &|i| prot.contains_key(&i))))
            .collect();
        for (li, b) in res {
            self.doc.layers[li].px = Arc::new(b);
        }
        self.doc.changed = true;
        self.doc.outline_dirty = true;
    }

    pub(super) fn adjust_window(&mut self, ctx: &egui::Context) {
        let Some(a) = &mut self.adj else { return };
        let mut changed = false;
        let mut all_toggle = None;
        let (mut ok, mut cancel) = (false, false);
        let target = match &a.an {
            Some(t) => format!(
                "{} · {} · {}",
                match &a.mask {
                    Some(m) => format!("고른 곳 {}칸", m.iter().filter(|v| **v).count()),
                    None => "전체".into(),
                },
                if t.l.id == "char" { "캐릭터".to_string() } else { t.l.name.clone() },
                if t.snap.len() > 1 { format!("모든 장({})", t.snap.len()) } else { "이 장".into() }
            ),
            None => format!(
                "{} · {}",
                if a.mask.is_some() { "고른 곳" } else { "전체" },
                if a.all { "모든 레이어".to_string() } else { self.doc.layer().name.clone() }
            ),
        };
        let all_label = if a.an.is_some() { "이 동작의 모든 장에 같이 적용" } else { "모든 레이어" };
        egui::Window::new("색 조정")
            .collapsible(false)
            .resizable(false)
            .default_pos(ctx.content_rect().right_top() + Vec2::new(-620.0, 60.0))
            .show(ctx, |ui| {
                ui.weak(target);
                let mut all = a.all;
                if ui.checkbox(&mut all, all_label).changed() {
                    all_toggle = Some(all);
                }
                let v = &mut a.v;
                let mut sl = |ui: &mut egui::Ui, x: &mut f64, r: std::ops::RangeInclusive<f64>, t: &str| {
                    changed |= ui.add(egui::Slider::new(x, r).step_by(1.0).text(t)).changed();
                };
                ui.strong("기본");
                sl(ui, &mut v.hue, -180.0..=180.0, "색조 °");
                sl(ui, &mut v.sat, -100.0..=100.0, "채도");
                sl(ui, &mut v.bri, -100.0..=100.0, "밝기");
                sl(ui, &mut v.con, -100.0..=100.0, "대비");
                ui.strong("색 균형");
                sl(ui, &mut v.cr, -100.0..=100.0, "청록 ↔ 빨강");
                sl(ui, &mut v.cg, -100.0..=100.0, "자홍 ↔ 초록");
                sl(ui, &mut v.cb, -100.0..=100.0, "노랑 ↔ 파랑");
                ui.strong("밝기 곡선");
                sl(ui, &mut v.cs, -100.0..=100.0, "어두운 곳");
                sl(ui, &mut v.cm, -100.0..=100.0, "중간");
                sl(ui, &mut v.ch, -100.0..=100.0, "밝은 곳");
                ui.horizontal(|ui| {
                    if ui.button("적용").clicked() {
                        ok = true;
                    }
                    if ui.button("취소").clicked() {
                        cancel = true;
                    }
                    if ui.button("처음으로").clicked() {
                        *v = Adj::default();
                        changed = true;
                    }
                });
            });
        if let Some(all) = all_toggle {
            let v = self.adj.as_ref().unwrap().v;
            self.adj_cancel();
            let mut s = self.adj_start(all);
            s.v = v;
            self.adj = Some(s);
            changed = true;
        }
        if changed {
            self.adj_preview();
        }
        if cancel {
            self.adj_cancel();
        } else if ok {
            let a = self.adj.take().unwrap();
            if a.an.is_some() && !a.v.is_zero() {
                self.status = "색을 조정했어요. 되돌리기로 돌아갈 수 있어요".into();
            } else if a.pushed && !a.v.is_zero() {
                self.status = "색을 조정했어요. 되돌리기로 돌아갈 수 있어요".into();
            } else if a.pushed {
                self.adj = Some(a);
                self.adj_cancel();
            }
        }
    }

    // ---------- 도트 크기 창 ----------
    /// tg: 0 고른 곳, 1 이 레이어, 2 모든 레이어. None 이면 고른 곳이 있으면 그것.
    pub(super) fn open_dz(&mut self, tg: Option<u8>) {
        self.dz_cancel();
        if self.an.mode == Mode::Anim {
            self.open_dz_anim(tg);
            return;
        }
        self.doc.commit_floating();
        let mut tg = tg.unwrap_or(if self.doc.sel.is_some() { 0 } else { 1 });
        if tg == 0 && self.doc.sel.is_none() {
            tg = 1;
        }
        let mask = if tg == 0 { self.doc.sel_mask() } else { None };
        let lis: Vec<usize> = if tg == 2 {
            self.doc
                .paint_layers()
                .into_iter()
                .filter(|i| self.doc.layers[*i].visible)
                .collect()
        } else {
            vec![self.doc.active]
        };
        let targets: Vec<(usize, Arc<Vec<Px>>)> = lis.into_iter().map(|i| (i, self.doc.layers[i].px.clone())).collect();
        let refs: Vec<&[Px]> = targets.iter().map(|(_, p)| p.as_slice()).collect();
        let bx = match &self.doc.sel {
            Some(s) if tg == 0 => Some((s.x0 as i32, s.y0 as i32, s.x1 - s.x0 + 1, s.y1 - s.y0 + 1)),
            _ => edit::content_box(&refs, self.doc.w, mask.as_deref()),
        };
        let Some(bx) = bx else {
            self.status = "바꿀 그림이 없어요".into();
            return;
        };
        let dk = edit::darkest(&refs, mask.as_deref());
        self.doc.checkpoint("도트 크기");
        self.dz = Some(DzSess {
            tg,
            targets,
            mask,
            sel0: self.doc.sel.clone(),
            bx,
            dk,
            w: bx.2,
            h: bx.3,
            line: true,
            lock: true,
            an: None,
        });
    }

    /// 애니메이션: 0 고른 곳, 1 이 장, 2 이 동작 모든 장
    fn open_dz_anim(&mut self, tg: Option<u8>) {
        if !self.anim_fx_ok("그대로 크기를 바꿀 수 없어요. 고른 곳을 벡터로 만든 뒤 크기를 바꿔 보세요") {
            return;
        }
        let mut tg = tg.unwrap_or(if self.ap.sel.is_some() { 0 } else { 1 });
        if tg == 0 && self.ap.sel.is_none() {
            tg = 1;
        }
        let w = self.doc.w;
        let mask = if tg == 0 { self.ap.sel.clone() } else { None };
        let l = self.ap_layer();
        let frs: Vec<usize> = if tg == 2 && !l.sh { (0..self.cur_anim().frames.len()).collect() } else { vec![self.fi()] };
        let snap: Vec<(usize, Vec<Px>, Option<Vec<Px>>)> =
            frs.into_iter().filter_map(|f| self.ap_get(f, &l).map(|(a, p0)| (f, a, p0))).collect();
        let refs: Vec<&[Px]> = snap.iter().map(|(_, p, _)| p.as_slice()).collect();
        let bx = match &mask {
            Some(m) => {
                let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
                for (i, _) in m.iter().enumerate().filter(|(_, v)| **v) {
                    let (x, y) = (i % w, i / w);
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
                (x0 != usize::MAX).then(|| (x0 as i32, y0 as i32, x1 - x0 + 1, y1 - y0 + 1))
            }
            None => edit::content_box(&refs, w, None),
        };
        let Some(bx) = bx else {
            self.status = "바꿀 그림이 없어요".into();
            return;
        };
        let dk = edit::darkest(&refs, mask.as_deref());
        let targets = snap.iter().map(|(f, a, _)| (*f, Arc::new(a.clone()))).collect();
        self.push_a();
        let sel0 = self.ap.sel.clone();
        self.dz = Some(DzSess {
            tg,
            targets,
            mask,
            sel0: None,
            bx,
            dk,
            w: bx.2,
            h: bx.3,
            line: true,
            lock: true,
            an: Some(AnimTg { l, snap, sel0 }),
        });
    }

    fn dz_cancel(&mut self) {
        if let Some(mut d) = self.dz.take() {
            if let Some(t) = d.an.take() {
                self.anim_tg_cancel(t);
                return;
            }
            for (li, px) in d.targets {
                if li < self.doc.layers.len() {
                    self.doc.layers[li].px = px;
                }
            }
            self.doc.sel = d.sel0;
            self.doc.drop_checkpoint();
            self.doc.changed = true;
            self.doc.outline_dirty = true;
        }
    }

    fn dz_preview(&mut self) {
        let Some(d) = &self.dz else { return };
        let (w, h) = (self.doc.w, self.doc.h);
        if let Some(t) = &d.an {
            let l = t.l.clone();
            let mut nm = None;
            let res: Vec<(usize, Vec<Px>, Option<Vec<Px>>)> = t
                .snap
                .iter()
                .map(|(f, aa, p0)| {
                    let (b, m) = edit::dz_apply(aa, w, h, d.bx, d.mask.as_deref(), d.w, d.h, d.line.then_some(d.dk).flatten());
                    nm = Some(m);
                    (*f, b, p0.clone())
                })
                .collect();
            let tg = d.tg;
            for (f, b, p0) in res {
                self.ap_put(f, &l, &b, p0.as_deref());
            }
            if tg == 0 {
                if let Some(m) = nm {
                    self.ap.flt = None;
                    self.ap.sel = m.iter().any(|v| *v).then_some(m);
                }
            }
            return;
        }
        let mut nm = None;
        let res: Vec<(usize, Vec<Px>)> = d
            .targets
            .iter()
            .map(|(li, px)| {
                let (b, m) = edit::dz_apply(px, w, h, d.bx, d.mask.as_deref(), d.w, d.h, d.line.then_some(d.dk).flatten());
                nm = Some(m);
                (*li, b)
            })
            .collect();
        let tg = d.tg;
        for (li, b) in res {
            self.doc.layers[li].px = Arc::new(b);
        }
        if tg == 0 {
            if let Some(m) = nm {
                self.doc.sel = Selection::from_mask(m, w);
            }
        }
        self.doc.changed = true;
        self.doc.outline_dirty = true;
    }

    pub(super) fn dz_window(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.dz else { return };
        let (bw, bh) = (d.bx.2, d.bx.3);
        let max = self.doc.w.max(self.doc.h) * 4;
        let mut changed = false;
        let (mut ok, mut cancel) = (false, false);
        let mut retarget = None;
        let has_sel = match &d.an {
            Some(t) => t.sel0.is_some(),
            None => d.sel0.is_some(),
        };
        let an = d.an.is_some();
        let lname = match &d.an {
            Some(t) if t.l.id == "char" => "캐릭터".to_string(),
            Some(t) => t.l.name.clone(),
            None => self.doc.layer().name.clone(),
        };
        let names = if an { ["고른 곳", "이 장", "이 동작 모든 장"] } else { ["고른 곳", "이 레이어", "보이는 모든 레이어"] };
        egui::Window::new("도트 크기 자유롭게")
            .collapsible(false)
            .resizable(false)
            .default_pos(ctx.content_rect().right_top() + Vec2::new(-620.0, 60.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (t, name) in [0u8, 1, 2].into_iter().zip(names) {
                        let en = t != 0 || has_sel;
                        if ui.add_enabled(en, egui::Button::new(name).selected(d.tg == t)).clicked() && d.tg != t {
                            retarget = Some(t);
                        }
                    }
                });
                if d.tg == 1 || an {
                    ui.weak(format!("레이어: {lname}"));
                }
                let mut pct = (d.w as f64 / bw as f64 * 100.0).round();
                if ui.add(egui::Slider::new(&mut pct, 10.0..=400.0).text("%")).changed() {
                    d.w = ((bw as f64 * pct / 100.0).round() as usize).clamp(1, max);
                    d.h = ((bh as f64 * pct / 100.0).round() as usize).clamp(1, max);
                    changed = true;
                }
                ui.horizontal(|ui| {
                    for p in [50, 200, 300] {
                        if ui.button(format!("{p}%")).clicked() {
                            d.w = (bw * p / 100).clamp(1, max);
                            d.h = (bh * p / 100).clamp(1, max);
                            changed = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("가로");
                    if ui.add(egui::DragValue::new(&mut d.w).range(1..=max)).changed() {
                        if d.lock {
                            d.h = ((d.w as f64 * bh as f64 / bw as f64).round() as usize).max(1);
                        }
                        changed = true;
                    }
                    ui.label("세로");
                    if ui.add(egui::DragValue::new(&mut d.h).range(1..=max)).changed() {
                        if d.lock {
                            d.w = ((d.h as f64 * bw as f64 / bh as f64).round() as usize).max(1);
                        }
                        changed = true;
                    }
                    ui.checkbox(&mut d.lock, "비율 지키기");
                });
                changed |= ui.checkbox(&mut d.line, "선 살리기(가장 어두운 색 먼저)").changed();
                ui.weak(format!(
                    "{bw}×{bh}칸 → {}×{}칸{}",
                    d.w,
                    d.h,
                    if d.w > self.doc.w || d.h > self.doc.h {
                        " · 캔버스 밖은 잘려요"
                    } else {
                        ""
                    }
                ));
                ui.horizontal(|ui| {
                    ok = ui.button("적용").clicked();
                    cancel = ui.button("취소").clicked();
                });
            });
        if let Some(t) = retarget {
            let k = d.w as f64 / bw as f64;
            self.dz_cancel();
            self.open_dz(Some(t));
            if let Some(d) = &mut self.dz {
                d.w = ((d.bx.2 as f64 * k).round() as usize).max(1);
                d.h = ((d.bx.3 as f64 * k).round() as usize).max(1);
            }
            changed = true;
        }
        if changed {
            self.dz_preview();
        }
        if cancel {
            self.dz_cancel();
        } else if ok {
            let d = self.dz.take().unwrap();
            if d.w == d.bx.2 && d.h == d.bx.3 {
                self.dz = Some(d);
                self.dz_cancel();
            } else {
                self.status = format!("{}×{} → {}×{}칸으로 바꿨어요", d.bx.2, d.bx.3, d.w, d.h);
            }
        }
    }

    // ---------- 팔레트 합치기 ----------
    fn pm_ensure(&mut self) {
        if self.pm.cache.is_none() {
            let comp = self.doc.composite_without_outline();
            let cols = edit::count_colors(&comp, None);
            self.pm.cache = Some((cols, comp));
        }
    }

    fn pm_merge(&mut self, list: Vec<(Vec<u32>, u32)>) {
        let mut to: HashMap<u32, Px> = HashMap::new();
        for (g, rep) in list {
            for k in g {
                if k != rep {
                    to.insert(k, edit::unkey(rep));
                }
            }
        }
        if to.is_empty() {
            return;
        }
        self.doc.commit_floating();
        self.doc.checkpoint("팔레트 합치기");
        let mut n = 0;
        for li in 0..self.doc.layers.len() {
            let b = edit::recolor(&self.doc.layers[li].px, &to);
            n += self.doc.write_layer(li, b);
        }
        if n == 0 {
            self.doc.drop_checkpoint();
            self.status = "바뀐 칸이 없어요".into();
            return;
        }
        self.pm.sel.clear();
        self.pm.rep = None;
        self.status = format!("{}색을 합쳤어요 ({n}칸). 되돌리기로 취소해요", to.len());
    }

    pub(super) fn pal_merge_panel(&mut self, ui: &mut egui::Ui) {
        self.pm.open = true;
        self.pm_ensure();
        let cols = self.pm.cache.as_ref().unwrap().0.clone();
        let cnt: HashMap<u32, usize> = cols.iter().copied().collect();
        self.pm.sel.retain(|k| cnt.contains_key(k));
        if self.pm.rep.is_some_and(|r| !self.pm.sel.contains(&r)) {
            self.pm.rep = None;
        }
        if self.pm.rep.is_none() && !self.pm.sel.is_empty() {
            self.pm.rep = self.pm.sel.iter().copied().max_by_key(|k| cnt[k]);
        }
        ui.horizontal(|ui| {
            ui.label(format!("{}색", cols.len()));
            for (s, t) in [(PalSort::Lum, "밝기"), (PalSort::Hue, "색상"), (PalSort::Count, "많이 쓴")] {
                ui.selectable_value(&mut self.pm.sort, s, t);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(2.0);
            for k in edit::pal_sorted(&cols, self.pm.sort) {
                let on = self.pm.sel.contains(&k);
                let c = edit::unkey(k);
                if sw(ui, c, on, false, &format!("{} · {}칸", color::hex(c), cnt[&k])).clicked() {
                    if on {
                        self.pm.sel.retain(|x| *x != k);
                    } else {
                        self.pm.sel.push(k);
                    }
                }
            }
        });
        if !self.pm.sel.is_empty() {
            let moved: usize = self.pm.sel.iter().filter(|k| Some(**k) != self.pm.rep).map(|k| cnt[k]).sum();
            ui.label(format!(
                "고른 색 {}개 · 바뀔 칸 {moved}개 (노란 테두리 = 남길 색, 눌러서 바꿔요)",
                self.pm.sel.len()
            ));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                for k in self.pm.sel.clone() {
                    if sw(ui, edit::unkey(k), false, Some(k) == self.pm.rep, &color::hex(edit::unkey(k))).clicked() {
                        self.pm.rep = Some(k);
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            let n = self.pm.sel.len();
            let t = if n < 2 {
                "색을 2개 이상 골라요".to_string()
            } else {
                format!("{n}색을 하나로 합치기")
            };
            if ui.add_enabled(n >= 2, egui::Button::new(t)).clicked() {
                let rep = self.pm.rep.unwrap();
                self.pm_merge(vec![(self.pm.sel.clone(), rep)]);
            }
            if ui.button("고른 것 풀기").clicked() {
                self.pm.sel.clear();
                self.pm.rep = None;
            }
        });
        ui.separator();
        ui.add(egui::Slider::new(&mut self.pm.tol, 1..=20).text("비슷한 색 묶음 정도"));
        let gs = edit::pal_groups(&cols, self.pm.tol as f64);
        if gs.is_empty() {
            ui.weak("비슷한 색 묶음이 없어요");
        } else {
            let after = cols.len() - gs.iter().map(|g| g.len() - 1).sum::<usize>();
            ui.label(format!("묶음 {}개 · {}색 → {after}색", gs.len(), cols.len()));
            if ui.button("묶음 모두 합치기").clicked() {
                let l = gs.iter().map(|g| (g.clone(), g[0])).collect();
                self.pm_merge(l);
                return;
            }
            for g in gs.iter().take(40) {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                    for k in g {
                        if sw(ui, edit::unkey(*k), false, *k == g[0], &color::hex(edit::unkey(*k))).clicked() {
                            self.pm.sel = g.clone();
                            self.pm.rep = Some(*k);
                        }
                    }
                    if ui.small_button("합치기").clicked() {
                        self.pm_merge(vec![(g.clone(), g[0])]);
                    }
                });
            }
        }
    }
}
