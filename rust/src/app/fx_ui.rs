//! 색상만 정리 · 고립 점 검사 · 좌우 비교 · 버전 보관 · 부분 보호 · PNG 빠른 저장 · 최근 작업(웹 fx.js · flow.js · works.js)
//! 모두 '형태 보존'이 먼저예요: 칸 자리·투명도는 바꾸지 않고, 보호한 칸은 자동 처리에서 빼요.

use super::*;
use crate::edit::{iso_scan, tidy_colors, Tidy};
use std::sync::Arc;

pub(super) struct TidySess {
    li: usize,
    a: Arc<Vec<Px>>,
    mask: Option<Vec<bool>>,
    strength: u32,
    r: Option<Tidy>,
    hi: bool,
    fin0: Vec<Px>,
}

pub(super) struct IsoSess {
    c: Vec<usize>,
    k: usize,
}

#[derive(Clone, PartialEq)]
pub(super) enum CmpRef {
    Src,
    Prev,
    Ver(String),
}

pub(super) struct Cmp {
    pub(super) r: CmpRef,
    pub(super) x: f32,
}

/// 비교 기준 '적용 직전' 그림
pub(super) struct Prev {
    w: usize,
    h: usize,
    px: Vec<Px>,
    label: String,
}

#[derive(Default)]
pub(super) struct FxState {
    pub(super) tidy: Option<TidySess>,
    pub(super) iso: Option<IsoSess>,
    pub(super) cmp: Option<Cmp>,
    pub(super) cmp_drag: bool,
    prev: Option<Prev>,
    cmp_tex: Option<(String, TextureHandle)>,
    src_tex: Option<(usize, TextureHandle)>,
    del_sure: Option<(String, f64)>,
}

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

const TEAL: Color32 = Color32::from_rgb(0, 170, 160);
const PINK: Color32 = Color32::from_rgb(212, 20, 90);

impl DotApp {
    /// 정리·검사 창이 열려 있으면 그리기를 막아요
    pub(super) fn fx_blocks(&self) -> Option<&'static str> {
        if self.fx.tidy.is_some() {
            Some("색상 정리 창을 닫으면 다시 그릴 수 있어요")
        } else if self.fx.iso.is_some() {
            Some("검사 창을 닫으면 다시 그릴 수 있어요")
        } else {
            None
        }
    }

    pub(super) fn set_prev(&mut self, label: &str, px: Vec<Px>) {
        self.fx.prev = Some(Prev { w: self.doc.w, h: self.doc.h, px, label: label.into() });
    }

    // ---------- 부분 보호 ----------
    pub(super) fn protect_sel(&mut self, on: bool) {
        self.doc.commit_floating();
        let Some(m) = self.doc.sel_mask() else { return };
        let fin = self.doc.composite();
        let mut n = 0;
        for (i, &b) in m.iter().enumerate() {
            if !b {
                continue;
            }
            if on {
                if let std::collections::hash_map::Entry::Vacant(e) = self.doc.protect.entry(i) {
                    e.insert(fin[i]);
                    n += 1;
                }
            } else if self.doc.protect.remove(&i).is_some() {
                n += 1;
            }
        }
        self.doc.dirty = true;
        self.status = match (on, n) {
            (true, 0) => "이미 보호한 칸이에요".into(),
            (true, n) => format!("{n}칸을 보호했어요. 자동 정리에서 이 칸은 그대로 둬요(손으로 그리는 건 돼요)"),
            (false, 0) => "보호한 칸이 없어요".into(),
            (false, n) => format!("{n}칸 보호를 풀었어요"),
        };
    }

    pub(super) fn protect_menu(&mut self, ui: &mut egui::Ui) {
        let has = self.doc.sel.is_some() || self.doc.floating.is_some();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(has, egui::Button::new("보호"))
                .on_hover_text("변환 다시 하기·색상 정리·색 조정·팔레트 합치기·색 줄이기·색 바꾸기·어둡게/밝게·고립 점 지우기에서 그대로 둬요")
                .clicked()
            {
                self.protect_sel(true);
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new("보호 풀기")).clicked() {
                self.protect_sel(false);
                ui.close();
            }
        });
        let n = self.doc.protect.len();
        if n > 0 && ui.button(format!("보호 모두 풀기 ({n}칸)")).clicked() {
            self.doc.protect.clear();
            self.doc.dirty = true;
            self.status = "보호를 모두 풀었어요".into();
            ui.close();
        }
        if ui.add_enabled(true, egui::Button::new("색상만 정리…")).clicked() {
            self.open_tidy();
            ui.close();
        }
    }

    // ---------- 색상만 정리 ----------
    pub(super) fn open_tidy(&mut self) {
        self.doc.commit_floating();
        self.close_tool_windows();
        self.fx.iso = None;
        let li = self.doc.active;
        if self.doc.layers[li].is_vec() || self.doc.layers[li].role == doc::Role::Outline {
            self.status = "이 레이어는 색상 정리를 할 수 없어요".into();
            return;
        }
        self.fx.tidy = Some(TidySess {
            li,
            a: self.doc.layers[li].px.clone(),
            mask: self.doc.sel_mask(),
            strength: 6,
            r: None,
            hi: true,
            fin0: self.doc.composite(),
        });
        self.tidy_preview();
    }

    fn tidy_preview(&mut self) {
        let Some(t) = &mut self.fx.tidy else { return };
        let prot = &self.doc.protect;
        let r = tidy_colors(&t.a, t.mask.as_deref(), &|i| prot.contains_key(&i), t.strength);
        self.doc.layers[t.li].px = Arc::new(r.b.clone());
        t.r = Some(r);
        self.doc.changed = true;
        self.doc.outline_dirty = true;
    }

    fn tidy_close(&mut self, apply: bool) {
        let Some(t) = self.fx.tidy.take() else { return };
        self.doc.layers[t.li].px = t.a.clone();
        if let (true, Some(r)) = (apply, &t.r) {
            if r.n > 0 {
                self.doc.checkpoint("색상만 정리");
                self.doc.layers[t.li].px = Arc::new(r.b.clone());
                self.set_prev("정리 직전", t.fin0);
                self.status = format!("색상을 정리했어요 (색 {}→{}개, {}칸). 되돌리기로 돌아갈 수 있어요", r.from, r.to, r.n);
            }
        }
        self.doc.changed = true;
        self.doc.outline_dirty = true;
        self.used_dirty = true;
    }

    pub(super) fn tidy_window(&mut self, ctx: &egui::Context) {
        let Some(t) = &mut self.fx.tidy else { return };
        let target = format!(
            "{} · {}{}",
            t.mask.as_ref().map_or("전체".to_string(), |m| format!("고른 곳 {}칸", m.iter().filter(|b| **b).count())),
            self.doc.layers[t.li].name,
            if self.doc.protect.is_empty() { String::new() } else { format!(" · 보호 {}칸 제외", self.doc.protect.len()) }
        );
        let (mut ch, mut ok, mut cancel) = (false, false, false);
        egui::Window::new("색상만 정리")
            .collapsible(false)
            .resizable(false)
            .default_pos(ctx.content_rect().right_top() + Vec2::new(-620.0, 60.0))
            .show(ctx, |ui| {
                ui.weak(target);
                ui.weak("칸 자리·투명도는 그대로 두고, 아주 비슷한 색만 많이 쓴 색으로 합쳐요.");
                let txt = if t.strength == 0 { "정리 강도 (변화 없음)" } else { "정리 강도" };
                ch |= ui.add(egui::Slider::new(&mut t.strength, 0..=20).text(txt)).changed();
                ui.checkbox(&mut t.hi, "바뀌는 칸 분홍으로 보기");
                if let Some(r) = &t.r {
                    ui.label(format!("색 {}개 → {}개 · 바뀌는 칸 {}개", r.from, r.to, r.n));
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(t.r.as_ref().is_some_and(|r| r.n > 0), egui::Button::new("적용")).clicked() {
                        ok = true;
                    }
                    if ui.button("취소").clicked() {
                        cancel = true;
                    }
                });
            });
        if ch {
            self.tidy_preview();
        }
        if ok || cancel {
            self.tidy_close(ok);
        }
    }

    // ---------- 고립 점 검사 ----------
    pub(super) fn open_iso(&mut self) {
        self.doc.commit_floating();
        if self.fx.tidy.is_some() {
            self.tidy_close(false);
        }
        let c = iso_scan(&self.doc.composite(), self.doc.w, self.doc.h);
        self.fx.iso = Some(IsoSess { c, k: 0 });
        self.iso_show();
    }

    fn iso_show(&mut self) {
        let Some(s) = &self.fx.iso else { return };
        let Some(&i) = s.c.get(s.k) else { return };
        let (x, y) = ((i % self.doc.w) as f32 + 0.5, (i / self.doc.w) as f32 + 0.5);
        let size = Vec2::new(self.doc.w as f32, self.doc.h as f32) * self.zoom;
        self.pan = size / 2.0 - Vec2::new(x, y) * self.zoom;
    }

    fn iso_del(&mut self) {
        let Some(s) = &self.fx.iso else { return };
        let Some(&i) = s.c.get(s.k) else { return };
        if self.doc.is_protected(i) {
            self.status = "보호한 칸이라 지우지 않아요".into();
            return;
        }
        let f0 = self.doc.composite();
        self.doc.checkpoint("고립 점 지우기");
        let mut skip = 0;
        for l in &mut self.doc.layers {
            if l.role == doc::Role::Outline || !l.visible || l.px[i][3] == 0 || l.is_vec() {
                continue;
            }
            if l.alpha_lock {
                skip += 1;
                continue;
            }
            Arc::make_mut(&mut l.px)[i] = CLEAR;
        }
        self.doc.changed = true;
        self.doc.outline_dirty = true;
        self.doc.refresh_outline();
        if self.doc.composite()[i][3] != 0 {
            self.doc.undo();
            self.doc.redo.pop();
            self.status = if skip > 0 { "빈칸 잠금이 켜진 레이어라 지우지 못했어요" } else { "이 점은 외곽선·벡터 레이어라 지우지 못했어요" }.into();
            return;
        }
        self.set_prev("지우기 직전", f0);
        let c = iso_scan(&self.doc.composite(), self.doc.w, self.doc.h);
        if let Some(s) = &mut self.fx.iso {
            s.c = c;
            s.k = s.k.min(s.c.len().saturating_sub(1));
        }
        self.iso_show();
        self.status = "지웠어요. 되돌리기로 살릴 수 있어요".into();
    }

    pub(super) fn iso_window(&mut self, ctx: &egui::Context) {
        let Some(s) = &self.fx.iso else { return };
        let n = s.c.len();
        let w = self.doc.w;
        let p = s.c.iter().filter(|i| self.doc.is_protected(**i)).count();
        let cur = s.c.get(s.k).copied();
        let prot = cur.is_some_and(|i| self.doc.is_protected(i));
        let mut act = 0;
        let mut open = true;
        egui::Window::new("고립 점 검사")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(ctx.content_rect().right_top() + Vec2::new(-560.0, 60.0))
            .show(ctx, |ui| {
                ui.weak("둘레 8칸이 모두 빈, 혼자 떨어진 점을 찾아요.");
                if n == 0 {
                    ui.label("혼자 떨어진 점이 없어요");
                } else {
                    ui.label(format!("후보 {n}개{}", if p > 0 { format!(" (보호한 칸 {p}개는 지우지 않아요)") } else { String::new() }));
                    if let Some(i) = cur {
                        ui.label(format!("{} / {n} · ({}, {})", s.k + 1, i % w, i / w));
                    }
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(n > 1, egui::Button::new("◀ 이전")).clicked() {
                        act = 1;
                    }
                    if ui.add_enabled(n > 1, egui::Button::new("다음 ▶")).clicked() {
                        act = 2;
                    }
                    if ui.add_enabled(n > 0 && !prot, egui::Button::new(if prot { "보호한 칸이에요" } else { "이 점 지우기" })).clicked() {
                        act = 3;
                    }
                    if ui.button("다시 찾기").clicked() {
                        act = 4;
                    }
                });
            });
        match act {
            1 | 2 => {
                if let Some(s) = &mut self.fx.iso {
                    s.k = if act == 1 { (s.k + n - 1) % n } else { (s.k + 1) % n };
                }
                self.iso_show();
            }
            3 => self.iso_del(),
            4 => {
                let c = iso_scan(&self.doc.composite(), self.doc.w, self.doc.h);
                self.fx.iso = Some(IsoSess { c, k: 0 });
                self.iso_show();
            }
            _ => {}
        }
        if !open {
            self.fx.iso = None;
        }
    }

    // ---------- 화면 위 표시 ----------
    pub(super) fn fx_overlay(&self, painter: &egui::Painter, origin: Pos2, vis: [i32; 4]) {
        let z = self.zoom;
        let w = self.doc.w;
        let cell = |i: usize| Rect::from_min_size(origin + Vec2::new((i % w) as f32, (i / w) as f32) * z, Vec2::splat(z));
        let [vx0, vy0, vx1, vy1] = vis;
        let visible = |i: usize| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            x >= vx0 - 1 && x <= vx1 && y >= vy0 - 1 && y <= vy1
        };
        if self.an.mode != anim_ui::Mode::Draw {
            return;
        }
        // 보호 칸: 청록 모서리
        for &i in self.doc.protect.keys() {
            if i >= w * self.doc.h || !visible(i) {
                continue;
            }
            let r = cell(i);
            let t = (z * 0.45).max(3.0);
            painter.add(egui::Shape::convex_polygon(
                vec![r.min, r.min + Vec2::new(t, 0.0), r.min + Vec2::new(0.0, t)],
                TEAL.gamma_multiply(0.75),
                Stroke::NONE,
            ));
        }
        if let Some(t) = &self.fx.tidy {
            if t.hi {
                if let Some(r) = &t.r {
                    for (i, &c) in r.ch.iter().enumerate() {
                        if c && visible(i) {
                            painter.rect_filled(cell(i), 0.0, PINK.gamma_multiply(0.5));
                        }
                    }
                }
            }
        }
        if let Some(s) = &self.fx.iso {
            for (k, &i) in s.c.iter().enumerate() {
                let on = k == s.k;
                let pad = if on { 4.0 } else { 2.0 };
                let r = cell(i).expand(pad);
                let col = if self.doc.is_protected(i) { TEAL } else { PINK };
                painter.rect_stroke(r.expand(1.0), 0.0, Stroke::new(if on { 3.0 } else { 1.5 }, Color32::WHITE), StrokeKind::Middle);
                painter.rect_stroke(r, 0.0, Stroke::new(if on { 3.0 } else { 1.5 }, col), StrokeKind::Middle);
            }
        }
    }

    // ---------- 좌우 비교 ----------
    pub(super) fn cmp_start(&mut self, r: Option<CmpRef>) {
        let r = r.unwrap_or(if self.doc.source.is_some() || self.fx.prev.is_none() { CmpRef::Src } else { CmpRef::Prev });
        match &mut self.fx.cmp {
            Some(c) => c.r = r,
            None => self.fx.cmp = Some(Cmp { r, x: 0.5 }),
        }
    }
    pub(super) fn cmp_end(&mut self) {
        self.fx.cmp = None;
        self.fx.cmp_drag = false;
    }

    pub(super) fn cmp_draw(&mut self, ctx: &egui::Context, painter: &egui::Painter, crect: Rect) {
        let Some(c) = &self.fx.cmp else { return };
        let sx = crect.left() + crect.width() * c.x;
        let left = Rect::from_min_max(crect.min, Pos2::new(sx, crect.bottom()));
        let p = painter.with_clip_rect(left.intersect(painter.clip_rect()));
        p.rect_filled(left, 0.0, Color32::from_gray(235));
        let label: String;
        match c.r.clone() {
            CmpRef::Src => {
                label = "불러온 원본".into();
                if let Some(s) = &self.doc.source {
                    let key = Arc::as_ptr(s) as usize;
                    if self.fx.src_tex.as_ref().is_none_or(|t| t.0 != key) {
                        let img = egui::ColorImage::from_rgba_unmultiplied([s.w, s.h], &s.data);
                        self.fx.src_tex = Some((key, ctx.load_texture("cmp_src", img, TextureOptions::LINEAR)));
                    }
                    let (sw, sh) = (s.w as f32, s.h as f32);
                    let k = (crect.width() / sw).min(crect.height() / sh);
                    let r = Rect::from_center_size(crect.center(), Vec2::new(sw * k, sh * k));
                    if let Some((_, t)) = &self.fx.src_tex {
                        p.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                }
            }
            r => {
                let (key, img): (String, Option<(usize, usize, Vec<Px>)>);
                (key, img, label) = match &r {
                    CmpRef::Prev => {
                        let pv = self.fx.prev.as_ref();
                        let lb = pv.map_or(String::new(), |p| p.label.clone());
                        (format!("prev{}", pv.map_or(0, |p| p.px.as_ptr() as usize)), pv.map(|p| (p.w, p.h, p.px.clone())), lb)
                    }
                    CmpRef::Ver(id) => {
                        let v = self.doc.versions.iter().find(|v| &v.id == id);
                        let lb = v.map_or(String::new(), |v| v.name.clone());
                        (id.clone(), v.map(|v| (v.w, v.h, v.px())), lb)
                    }
                    _ => unreachable!(),
                };
                if let Some((w, h, px)) = img.filter(|i| i.0 == self.doc.w && i.1 == self.doc.h) {
                    if self.fx.cmp_tex.as_ref().is_none_or(|t| t.0 != key) {
                        let ci = egui::ColorImage::new([w, h], px.iter().map(|q| c32(*q)).collect());
                        self.fx.cmp_tex = Some((key, ctx.load_texture("cmp_ref", ci, TextureOptions::NEAREST)));
                    }
                    if let Some((_, t)) = &self.fx.cmp_tex {
                        p.image(t.id(), crect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                } else {
                    p.text(left.left_center() + Vec2::new(8.0, 0.0), egui::Align2::LEFT_CENTER, "크기가 달라 비교할 수 없어요", egui::FontId::proportional(13.0), Color32::DARK_GRAY);
                }
            }
        }
        painter.line_segment([Pos2::new(sx, crect.top()), Pos2::new(sx, crect.bottom())], Stroke::new(4.0, Color32::WHITE));
        painter.line_segment([Pos2::new(sx, crect.top()), Pos2::new(sx, crect.bottom())], Stroke::new(2.0, PINK));
        painter.circle(Pos2::new(sx, crect.center().y), 9.0, PINK, Stroke::new(2.0, Color32::WHITE));
        let tag = |t: &str, x: f32, right: bool| {
            let g = painter.layout_no_wrap(t.to_string(), egui::FontId::proportional(12.0), Color32::WHITE);
            let w = g.size().x + 10.0;
            let x0 = if right { x - w - 6.0 } else { x + 6.0 };
            let r = Rect::from_min_size(Pos2::new(x0, crect.top() + 6.0), Vec2::new(w, 18.0));
            painter.rect_filled(r, 2.0, Color32::from_rgba_unmultiplied(20, 16, 26, 190));
            painter.galley(r.min + Vec2::new(5.0, 2.0), g, Color32::WHITE);
        };
        if !label.is_empty() {
            tag(&label, sx, true);
        }
        tag("지금", sx, false);
    }

    /// 비교 줄(옵션 줄 대신)
    pub(super) fn cmp_bar(&mut self, ui: &mut egui::Ui) {
        let Some(c) = &self.fx.cmp else { return };
        let cur = c.r.clone();
        ui.horizontal_wrapped(|ui| {
            ui.strong("좌우 비교");
            ui.separator();
            ui.label("왼쪽 기준");
            let mut pick = None;
            if ui.add_enabled(self.doc.source.is_some(), egui::Button::new("불러온 원본").selected(cur == CmpRef::Src)).clicked() {
                pick = Some(CmpRef::Src);
            }
            let pl = self.fx.prev.as_ref().map_or("적용 직전".to_string(), |p| p.label.clone());
            if ui.add_enabled(self.fx.prev.is_some(), egui::Button::new(pl).selected(cur == CmpRef::Prev)).clicked() {
                pick = Some(CmpRef::Prev);
            }
            let vs: Vec<(String, String)> = self.doc.versions.iter().map(|v| (v.id.clone(), format!("{} ({}×{} · {}색)", v.name, v.w, v.h, v.colors))).collect();
            let sel = match &cur {
                CmpRef::Ver(id) => vs.iter().find(|v| &v.0 == id).map_or("버전과 비교…".to_string(), |v| v.1.clone()),
                _ => if vs.is_empty() { "저장한 버전 없음".to_string() } else { "버전과 비교…".to_string() },
            };
            ui.add_enabled_ui(!vs.is_empty(), |ui| {
                egui::ComboBox::from_id_salt("cmp_ver").selected_text(sel).show_ui(ui, |ui| {
                    for (id, n) in &vs {
                        if ui.selectable_label(cur == CmpRef::Ver(id.clone()), n).clicked() {
                            pick = Some(CmpRef::Ver(id.clone()));
                        }
                    }
                });
            });
            ui.weak(if cur == CmpRef::Src { "원본을 캔버스에 맞춰 보여요" } else { "캔버스를 끌어 분할선을 옮겨요" });
            if ui.button("비교 끝내기 (Esc)").clicked() {
                self.cmp_end();
            }
            if let (Some(p), Some(c)) = (pick, &mut self.fx.cmp) {
                c.r = p;
            }
        });
    }

    // ---------- 버전 보관 ----------
    pub(super) fn versions_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("지금 버전 저장").clicked() {
                self.doc.commit_floating();
                let v = self.doc.make_version(&format!("버전 {}", self.doc.versions.len() + 1));
                self.status = format!("'{}'을 저장했어요 ({}×{} · {}색)", v.name, v.w, v.h, v.colors);
                self.doc.versions.push(v);
                self.doc.dirty = true;
            }
            if ui
                .add_enabled(self.doc.source.is_some(), egui::Button::new("설정 3가지 저장"))
                .on_hover_text("손본 칸·레이어는 그대로 두고 변환 설정만 바꿔(기존 기본값·색 수만 늘리기·보정 끔) 각각 버전으로 남겨요")
                .clicked()
            {
                self.ver_tri();
            }
            if ui.button("비교").clicked() {
                self.cmp_start(None);
            }
        });
        let src_key = self.doc.src_key();
        let mut act: Option<(u8, usize)> = None;
        for (i, v) in self.doc.versions.iter_mut().enumerate().rev() {
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut v.name).desired_width(130.0));
            });
            let conv = &v.state.conv_summary();
            ui.weak(format!("{}×{} · {}색 · {}{}", v.w, v.h, v.colors, conv, if v.src_key != src_key { " · 다른 원본" } else { "" }));
            ui.horizontal(|ui| {
                if ui.small_button("비교").clicked() {
                    act = Some((0, i));
                }
                if ui.small_button("복원").clicked() {
                    act = Some((1, i));
                }
                let sure = self.fx.del_sure.as_ref().is_some_and(|(id, t)| id == &v.id && now() - t < 3.0);
                if ui.small_button(if sure { "정말 삭제" } else { "삭제" }).clicked() {
                    act = Some((if sure { 3 } else { 2 }, i));
                }
            });
        }
        if self.doc.versions.is_empty() {
            ui.weak("저장한 버전이 없어요. 버전은 작업과 함께 저장돼요.");
        }
        match act {
            Some((0, i)) => {
                let id = self.doc.versions[i].id.clone();
                self.cmp_start(Some(CmpRef::Ver(id)));
            }
            Some((1, i)) => {
                let v = self.doc.versions[i].clone();
                let f0 = self.doc.composite();
                match self.doc.restore_version(&v) {
                    Ok(()) => {
                        self.fx.prev = Some(Prev { w: v.w, h: v.h, px: f0, label: "복원 직전".into() });
                        self.fit_next = true;
                        self.used_dirty = true;
                        self.status = format!("'{}'으로 돌아왔어요. 되돌리기로 취소할 수 있어요", v.name);
                    }
                    Err(e) => self.status = e,
                }
            }
            Some((2, i)) => self.fx.del_sure = Some((self.doc.versions[i].id.clone(), now())),
            Some((3, i)) => {
                let v = self.doc.versions.remove(i);
                if self.fx.cmp.as_ref().is_some_and(|c| c.r == CmpRef::Ver(v.id.clone())) {
                    self.cmp_start(Some(CmpRef::Src));
                }
                self.fx.del_sure = None;
                self.doc.dirty = true;
                self.status = "버전을 지웠어요".into();
            }
            _ => {}
        }
    }

    fn ver_tri(&mut self) {
        self.doc.commit_floating();
        let s0 = self.doc.conv.clone();
        let snap = (self.doc.layers.clone(), self.doc.dirty);
        for (nm, k) in [("기존 기본값", "legacy"), ("색 수만 늘리기", "more"), ("보정 끔", "off")] {
            crate::convert::apply_preset(&mut self.doc.conv, k);
            if self.doc.conv.raw {
                self.doc.conv.raw_fx = true;
            }
            self.doc.run_conversion();
            let sum = doc::conv_summary(&self.doc.conv);
            let v = self.doc.make_version(&format!("{nm} ({sum})"));
            self.doc.versions.push(v);
            self.doc.layers = snap.0.clone();
            self.doc.conv = s0.clone();
        }
        self.doc.changed = true;
        self.doc.outline_dirty = true;
        self.doc.dirty = true;
        self.status = "세 가지 설정을 버전으로 저장했어요. 비교에서 골라 봐요".into();
    }

    // ---------- PNG 빠른 저장 ----------
    pub(super) fn quick_save(&mut self) {
        self.doc.commit_floating();
        let dir = self
            .path
            .as_ref()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .or_else(|| (!self.prefs.qs_dir.is_empty()).then(|| PathBuf::from(&self.prefs.qs_dir)))
            .or_else(|| rfd::FileDialog::new().set_title("빠른 저장 폴더 고르기").pick_folder());
        let Some(dir) = dir else { return };
        if self.path.is_none() {
            self.prefs.qs_dir = dir.to_string_lossy().into();
            self.prefs.save();
        }
        let base: String = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .map(String::from)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| if self.doc.source_name.is_empty() { "sprite".into() } else { self.doc.source_name.clone() })
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let px = self.doc.composite();
        let nc = px.iter().filter(|c| c[3] != 0).map(|c| [c[0], c[1], c[2]]).collect::<std::collections::HashSet<_>>().len();
        self.doc.qs_ver += 1;
        self.doc.dirty = true;
        let name = format!("{base}_{}x{}_{nc}c_v{:02}.png", self.doc.w, self.doc.h, self.doc.qs_ver);
        let path = dir.join(&name);
        match doc::encode_png(self.doc.w, self.doc.h, &px.iter().flatten().copied().collect::<Vec<u8>>()).and_then(|b| std::fs::write(&path, b).map_err(|e| e.to_string())) {
            Ok(()) => self.status = format!("빠른 저장: {}", path.display()),
            Err(e) => self.status = format!("저장하지 못했어요: {e}"),
        }
    }

    // ---------- 최근 작업 · 자동 저장 ----------
    pub(super) fn add_recent(&mut self, p: &std::path::Path) {
        let s = p.to_string_lossy().to_string();
        self.prefs.recent.retain(|x| x != &s);
        self.prefs.recent.insert(0, s);
        self.prefs.recent.truncate(10);
        self.prefs.save();
    }

    pub(super) fn recent_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("최근 작업", |ui| {
            if self.prefs.recent.is_empty() {
                ui.weak("아직 없어요");
            }
            let mut open = None;
            for r in &self.prefs.recent {
                let p = std::path::Path::new(r);
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or(r);
                if ui.button(name).on_hover_text(r).clicked() {
                    open = Some(p.to_path_buf());
                    ui.close();
                }
            }
            if !self.prefs.recent.is_empty() && ui.button("목록 비우기").clicked() {
                self.prefs.recent.clear();
                self.prefs.save();
            }
            if let Some(p) = open {
                self.open_path(&p);
            }
        });
    }

    /// 1분마다(바뀐 게 있으면) 자동 저장 파일에 남겨요. 다음에 그냥 열면 이어서 해요.
    pub(super) fn autosave_tick(&mut self) {
        let t = now();
        if !self.doc.dirty || self.allow_close || t - self.last_autosave < 60.0 {
            return;
        }
        self.last_autosave = t;
        if let Some(p) = crate::prefs::autosave_path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            // 떠 있는 조각도 빠지지 않게 잠깐 내려놓은 모습으로 남겨요
            let of = self.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            let r = self.doc.with_floating_down(|d| d.save_autosave(&p, &self.palette, &of));
            if let Err(e) = r {
                self.status = format!("자동 저장을 못 했어요: {e}");
                return;
            }
            self.autosaved = true;
        }
    }

    /// 저장했거나 버린 그림의 자동 저장본을 치워요. 다른 창이 남긴 것은 건드리지 않아요.
    pub(super) fn autosave_clear(&mut self) {
        if !std::mem::take(&mut self.autosaved) {
            return;
        }
        if let Some(p) = crate::prefs::autosave_path() {
            let _ = std::fs::remove_file(p);
        }
    }

    /// 켤 때: 저장 못 한 작업이 있으면 그것을, 없으면 마지막 작업 파일을 열어요.
    pub(super) fn resume_last(&mut self) {
        if let Some(p) = crate::prefs::autosave_path().filter(|p| p.exists()) {
            // 창을 두 개 켜도 섞이지 않게 자동 저장본 안에 적힌 이름을 먼저 봐요
            let of = Document::autosave_of(&p).unwrap_or_else(|| self.prefs.autosave_of.clone());
            if crate::prefs::autosave_is_newer(&p, &of) {
                if let Ok((d, pal)) = Document::load_project(&p) {
                    if !pal.is_empty() {
                        self.palette = pal;
                    }
                    self.replace_doc(d, (!of.is_empty()).then(|| PathBuf::from(of)));
                    self.doc.dirty = true;
                    self.autosaved = true;
                    self.status = "저장하지 않은 지난번 작업을 이어서 열었어요".into();
                    return;
                }
            } else {
                // 작업 파일이 더 새것이면 옛 자동 저장본은 쓸모없어요
                let _ = std::fs::remove_file(&p);
                if self.prefs.last_file.is_empty() {
                    self.prefs.last_file = of;
                }
            }
        }
        let last = PathBuf::from(&self.prefs.last_file);
        if last.is_file() {
            self.open_path(&last);
        }
    }

    /// 다음에 켤 때 이어서 열 작업 파일을 적어 둬요
    pub(super) fn remember_file(&mut self) {
        let s = self.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        if s != self.prefs.last_file {
            self.prefs.last_file = s;
            self.prefs.save();
        }
    }
}
