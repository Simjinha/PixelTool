//! 색 패널: 주색·보조색, 명암 단계(휴 시프트)와 저장한 줄, 휴 시프트 설정·칠한 색 연동, 팔레트 모음, 내 팔레트(저장·불러오기·내보내기), 그림에 쓴 색.

use super::*;
use crate::prefs::{HueShift, NamedPal};
use std::sync::Arc;

impl DotApp {
    /// 지금 화면의 스포이드 도구를 골라요. 한 번 찍으면 연필로 바뀌어요.
    pub(super) fn pick_tool(&mut self) {
        self.back_tool = None;
        if self.an.mode == anim_ui::Mode::Anim {
            self.an.tool = anim_ui::ATool::Pick;
        } else {
            self.tool = Tool::Picker;
        }
    }

    fn picking(&self) -> bool {
        if self.an.mode == anim_ui::Mode::Anim {
            self.an.tool == anim_ui::ATool::Pick
        } else {
            self.tool == Tool::Picker
        }
    }

    /// 왼쪽 도구 상자 아래: 주색·보조색 칸(누르면 색 고르기 창), 맞바꾸기, 스포이드, 색 고르기 창
    pub(super) fn color_box(&mut self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(Vec2::new(48.0, 48.0), Sense::hover());
        let b2 = Rect::from_min_size(r.min + Vec2::new(18.0, 18.0), Vec2::splat(30.0));
        let b1 = Rect::from_min_size(r.min, Vec2::splat(30.0));
        // 뒤에 등록한 쪽(주색)이 위에 있어요
        let r2 = ui.interact(b2, ui.scope_id().with("sw2"), Sense::click()).on_hover_text("보조색 (오른쪽 버튼) · 눌러서 고르기");
        let r1 = ui.interact(b1, ui.scope_id().with("sw1"), Sense::click()).on_hover_text("주색 (왼쪽 버튼) · 눌러서 고르기");
        let p = ui.painter();
        let ring = |on: bool| if on { Stroke::new(2.0, ui.visuals().selection.bg_fill) } else { Stroke::new(1.0, Color32::GRAY) };
        p.rect_filled(b2, 2.0, c32(self.secondary));
        p.rect_stroke(b2, 2.0, ring(self.color_win && self.color_win_sec), StrokeKind::Outside);
        p.rect_filled(b1, 2.0, c32(self.primary));
        p.rect_stroke(b1, 2.0, if self.color_win && !self.color_win_sec { ring(true) } else { Stroke::new(1.0, Color32::WHITE) }, StrokeKind::Outside);
        if r1.clicked() {
            self.color_win = !(self.color_win && !self.color_win_sec);
            self.color_win_sec = false;
        } else if r2.clicked() {
            self.color_win = !(self.color_win && self.color_win_sec);
            self.color_win_sec = true;
        }
        if ui.small_button(ic(Icon::Swap)).on_hover_text("주색·보조색 맞바꾸기 (X)").clicked() {
            std::mem::swap(&mut self.primary, &mut self.secondary);
        }
        ui.add_space(4.0);
        let w = Vec2::new(72.0, 26.0);
        if ui
            .add(egui::Button::new("스포이드").selected(self.picking()).min_size(w))
            .on_hover_text("그림에서 색을 찍어요 (I). 한 번 찍으면 연필로 바뀌어요. 오른쪽 버튼은 보조색")
            .clicked()
        {
            self.pick_tool();
        }
        if ui
            .add(egui::Button::new("색 고르기").selected(self.color_win).min_size(w))
            .on_hover_text("색상환·16진수·팔레트로 색을 고르는 창")
            .clicked()
        {
            self.color_win = !self.color_win;
        }
    }

    /// 색 고르기 창(왼쪽 도구 상자 옆에 떠요)
    pub(super) fn color_window(&mut self, ctx: &egui::Context) {
        if !self.color_win || matches!(self.an.mode, anim_ui::Mode::Rig | anim_ui::Mode::Space) {
            return;
        }
        if self.used_dirty && self.drag.is_none() {
            self.used = self.doc.used_colors(256);
            self.used_dirty = false;
        }
        let mut open = true;
        egui::Window::new("색 고르기")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_pos(ctx.content_rect().min + Vec2::new(92.0, 110.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.color_win_sec, false, "주색");
                    ui.selectable_value(&mut self.color_win_sec, true, "보조색");
                    if ui.small_button(ic(Icon::Swap)).on_hover_text("맞바꾸기 (X)").clicked() {
                        std::mem::swap(&mut self.primary, &mut self.secondary);
                    }
                    if ui
                        .add(egui::Button::new((ic(Icon::Picker), "스포이드")).selected(self.picking()))
                        .on_hover_text("그림에서 찍기. 한 번 찍으면 연필로 바뀌어요")
                        .clicked()
                    {
                        self.pick_tool();
                    }
                });
                let sec = self.color_win_sec;
                ui.spacing_mut().slider_width = 230.0;
                let mut c = c32(if sec { self.secondary } else { self.primary });
                if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) {
                    self.set_target(px_of(c));
                }
                let mut hx = color::hex(if sec { self.secondary } else { self.primary });
                ui.horizontal(|ui| {
                    ui.label("16진수");
                    if ui.add(egui::TextEdit::singleline(&mut hx).desired_width(80.0)).changed() {
                        if let Some(c) = color::unhex(&hx) {
                            self.set_target(c);
                        }
                    }
                });
                let rows: [(&str, Vec<Px>); 2] = [
                    ("팔레트", self.palette.clone()),
                    ("그림에 쓴 색", self.used.iter().take(64).map(|u| u.0).collect()),
                ];
                for (label, cols) in rows {
                    if cols.is_empty() {
                        continue;
                    }
                    ui.add_space(4.0);
                    ui.weak(label);
                    ui.horizontal_wrapped(|ui| {
                        ui.set_max_width(250.0);
                        ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                        for c in cols {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                            ui.painter().rect_filled(r, 2.0, c32(c));
                            let on = c == if sec { self.secondary } else { self.primary };
                            ui.painter().rect_stroke(
                                r,
                                2.0,
                                if on { Stroke::new(2.0, Color32::WHITE) } else { Stroke::new(1.0, Color32::from_gray(60)) },
                                StrokeKind::Inside,
                            );
                            let resp = resp.on_hover_text(color::hex(c));
                            if resp.clicked() {
                                self.set_target(c);
                            }
                            if resp.secondary_clicked() {
                                self.secondary = c;
                            }
                        }
                    });
                }
            });
        if !open {
            self.color_win = false;
        }
    }

    /// 색 고르기 창에서 고른 쪽(주색 또는 보조색)을 바꿔요
    fn set_target(&mut self, c: Px) {
        if self.color_win_sec {
            self.secondary = c;
        } else {
            self.set_primary(c, false);
        }
    }

    /// 색 고르기. keep_base면 명암 단계 기본색은 그대로(단계 칸을 눌렀을 때).
    pub(super) fn set_primary(&mut self, c: Px, keep_base: bool) {
        self.primary = c;
        if !keep_base {
            self.ramp_base = c;
        }
        if let Some(t) = self.back_tool.take() {
            self.tool = t;
        }
    }

    pub(super) fn swatch_btn(&mut self, ui: &mut egui::Ui, c: Px, size: f32, keep_base: bool) {
        let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
        ui.painter().rect_filled(r, 2.0, c32(c));
        let sel = c == self.primary;
        ui.painter().rect_stroke(
            r,
            2.0,
            Stroke::new(
                if sel { 2.0 } else { 1.0 },
                if sel { Color32::WHITE } else { Color32::from_gray(70) },
            ),
            StrokeKind::Inside,
        );
        let resp = resp.on_hover_text(format!("{}  (왼쪽 = 주색, 오른쪽 = 보조색)", color::hex(c)));
        if resp.clicked() {
            self.set_primary(c, keep_base);
        }
        if resp.secondary_clicked() {
            self.secondary = c;
        }
    }

    pub(super) fn color_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("주색");
            let mut c = c32(self.primary);
            if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::OnlyBlend).changed() {
                self.set_primary(px_of(c), false);
            }
            ui.label("보조색");
            let mut c2 = c32(self.secondary);
            if egui::color_picker::color_edit_button_srgba(ui, &mut c2, egui::color_picker::Alpha::OnlyBlend).changed() {
                self.secondary = px_of(c2);
            }
            if ui.small_button(ic(Icon::Swap)).on_hover_text("맞바꾸기 (X)").clicked() {
                std::mem::swap(&mut self.primary, &mut self.secondary);
                self.ramp_base = self.primary;
            }
            if ui
                .small_button(ic(Icon::Picker))
                .on_hover_text("스포이드 (한 번 찍으면 연필로 바뀌어요)")
                .clicked()
            {
                self.pick_tool();
            }
        });
        let mut hx = color::hex(self.primary);
        ui.horizontal(|ui| {
            ui.label("16진수");
            if ui.add(egui::TextEdit::singleline(&mut hx).desired_width(80.0)).changed() {
                if let Some(c) = color::unhex(&hx) {
                    self.set_primary(c, false);
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(format!("명암 단계 · 기본색 {}", color::hex(self.ramp_base)));
            if self.ramp_base != self.primary && ui.small_button("주색을 기본색으로").clicked() {
                self.ramp_base = self.primary;
            }
        });
        let ramp = color::ramp_of(self.ramp_base, &self.prefs.hs);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for c in ramp.clone() {
                self.swatch_btn(ui, c, 22.0, true);
            }
            if ui
                .small_button("줄 저장")
                .on_hover_text("이 작업에 명암 줄을 남겨요(최대 12줄)")
                .clicked()
            {
                if self.doc.ramps.len() >= 12 {
                    self.doc.ramps.remove(0);
                }
                self.doc.ramps.push(ramp.clone());
                self.doc.dirty = true;
            }
        });
        let mut rm = None;
        for (ri, row) in self.doc.ramps.clone().iter().enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for c in row {
                    self.swatch_btn(ui, *c, 16.0, true);
                }
                if ui.small_button("빼기").clicked() {
                    rm = Some(ri);
                }
            });
        }
        if let Some(i) = rm {
            self.doc.ramps.remove(i);
            self.doc.dirty = true;
        }
        egui::CollapsingHeader::new("휴 시프트 설정")
            .default_open(false)
            .show(ui, |ui| self.hue_shift_panel(ui));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("팔레트");
            let cur = self.preset;
            egui::ComboBox::from_id_salt("preset")
                .selected_text(color::PRESETS.get(cur).map_or("내 팔레트", |p| p.name))
                .show_ui(ui, |ui| {
                    for (i, p) in color::PRESETS.iter().enumerate() {
                        if ui.selectable_label(cur == i, p.name).clicked() {
                            self.preset = i;
                            self.palette = p.colors.iter().filter_map(|h| color::unhex(h)).collect();
                        }
                    }
                });
            if ui.small_button("+").on_hover_text("주색을 팔레트에 더하기").clicked() && !self.palette.contains(&self.primary) {
                self.palette.push(self.primary);
                self.preset = usize::MAX;
            }
            if ui.small_button("−").on_hover_text("주색을 팔레트에서 빼기").clicked() {
                let p = self.primary;
                self.palette.retain(|c| *c != p);
                self.preset = usize::MAX;
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(2.0);
            for c in self.palette.clone() {
                self.swatch_btn(ui, c, 20.0, false);
            }
        });
        ui.add_space(6.0);
        if self.used_dirty && self.drag.is_none() {
            self.used = self.doc.used_colors(256);
            self.used_dirty = false;
        }
        ui.horizontal(|ui| {
            ui.label(format!("그림에 쓴 색 ({})", self.used.len()));
            if ui
                .small_button("팔레트로")
                .on_hover_text("그림에 쓴 색으로 팔레트를 바꿔요")
                .clicked()
            {
                self.palette = self.used.iter().map(|u| u.0).collect();
                self.preset = usize::MAX;
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(2.0);
            for (c, _) in self.used.clone().into_iter().take(96) {
                self.swatch_btn(ui, c, 16.0, false);
            }
        });
        egui::CollapsingHeader::new("내 팔레트")
            .default_open(false)
            .show(ui, |ui| self.my_palettes(ui));
    }

    fn hue_shift_panel(&mut self, ui: &mut egui::Ui) {
        let before = self.prefs.hs.clone();
        let mut hs = before.clone();
        ui.horizontal(|ui| {
            ui.label("단계 수");
            for n in 2..=5 {
                ui.selectable_value(&mut hs.n, n, n.to_string());
            }
            if ui.small_button("처음으로").clicked() {
                hs = HueShift::default();
            }
        });
        ui.label("어두운 쪽 (푸른빛으로)");
        let sliders = |ui: &mut egui::Ui, v: &mut f64, r: std::ops::RangeInclusive<f64>, t: &str| {
            ui.add(egui::Slider::new(v, r).step_by(1.0).text(t)).drag_stopped()
        };
        let mut end = false;
        end |= sliders(ui, &mut hs.dark_h, -30.0..=30.0, "색조 °");
        end |= sliders(ui, &mut hs.dark_s, -50.0..=50.0, "채도 %");
        end |= sliders(ui, &mut hs.dark_l, 2.0..=25.0, "밝기 %");
        end |= ui
            .add(
                egui::Slider::new(&mut hs.dark_m, 0.5..=2.0)
                    .step_by(0.01)
                    .text("단계마다 더 크게 ×"),
            )
            .drag_stopped();
        ui.label("밝은 쪽 (노란빛으로)");
        end |= sliders(ui, &mut hs.light_h, -30.0..=30.0, "색조 °");
        end |= sliders(ui, &mut hs.light_s, -50.0..=50.0, "채도 %");
        end |= sliders(ui, &mut hs.light_l, 2.0..=25.0, "밝기 %");
        ui.checkbox(&mut self.hs_link, "칠한 색과 연동 (지금 램프 색을 쓴 칸도 같이 바뀌어요)");
        if hs != before {
            if self.hs_link && self.hs_sess.is_none() {
                let cells = self.hs_scan(&before);
                if !cells.is_empty() {
                    self.doc.commit_floating();
                    self.doc.checkpoint("휴 시프트 연동");
                }
                self.hs_sess = Some(cells);
            }
            self.prefs.hs = hs;
            self.prefs.save();
            if let Some(cells) = &self.hs_sess {
                let cells = cells.clone();
                self.hs_apply(&cells);
            }
        }
        if end || (hs_changed_discrete(&before, &self.prefs.hs) && self.hs_sess.is_some()) {
            if let Some(c) = self.hs_sess.take() {
                if !c.is_empty() {
                    self.status = format!("칸 {}개를 새 램프 색으로 바꿨어요. 되돌리기로 취소해요", c.len());
                }
            }
        }
    }

    /// 지금 램프(기본색 빼고)와 같은 색을 쓴 칸: (레이어, 칸, 단계 차이)
    fn hs_scan(&self, hs: &HueShift) -> Vec<(usize, usize, i32)> {
        let r = color::ramp_of(self.ramp_base, hs);
        let m = (r.len() - 1) / 2;
        let mut idx: Vec<([u8; 3], i32)> = vec![];
        for (k, c) in r.iter().enumerate() {
            let key = [c[0], c[1], c[2]];
            if k != m && key != [self.ramp_base[0], self.ramp_base[1], self.ramp_base[2]] && !idx.iter().any(|e| e.0 == key) {
                idx.push((key, k as i32 - m as i32));
            }
        }
        let mut cells = vec![];
        for (li, l) in self.doc.layers.iter().enumerate() {
            if l.role == Role::Outline {
                continue;
            }
            for (i, p) in l.px.iter().enumerate() {
                if p[3] == 0 || self.doc.is_protected(i) {
                    continue;
                }
                if let Some(e) = idx.iter().find(|e| e.0 == [p[0], p[1], p[2]]) {
                    cells.push((li, i, e.1));
                }
            }
        }
        cells
    }

    fn hs_apply(&mut self, cells: &[(usize, usize, i32)]) {
        let r = color::ramp_of(self.ramp_base, &self.prefs.hs);
        let m = (r.len() - 1) as i32 / 2;
        for &(li, i, off) in cells {
            let Some(l) = self.doc.layers.get_mut(li) else { continue };
            let c = r[(m + off).clamp(0, r.len() as i32 - 1) as usize];
            let px = Arc::make_mut(&mut l.px);
            if let Some(p) = px.get_mut(i) {
                *p = [c[0], c[1], c[2], p[3]];
            }
        }
        self.doc.changed = true;
        self.doc.outline_dirty = true;
    }

    fn my_palettes(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("그림 색으로 저장").clicked() {
                let cols: Vec<String> = self.doc.used_colors(256).iter().map(|u| color::hex(u.0)).collect();
                self.add_pal("그림 색".into(), cols);
            }
            if ui.button("명암 줄로 저장").clicked() {
                let cols = color::ramp_of(self.ramp_base, &self.prefs.hs)
                    .iter()
                    .map(|c| color::hex(*c))
                    .collect();
                self.add_pal(format!("명암 줄 {}", color::hex(self.ramp_base)), cols);
            }
            if ui.button("지금 팔레트 저장").clicked() {
                let cols = self.palette.iter().map(|c| color::hex(*c)).collect();
                self.add_pal("내 팔레트".into(), cols);
            }
            if ui.button("파일 불러오기…").on_hover_text(".hex · .gpl · .txt").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("팔레트", &["hex", "gpl", "txt"]).pick_file() {
                    match std::fs::read_to_string(&p) {
                        Ok(t) => {
                            let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("팔레트").to_string();
                            self.add_pal(name, parse_palette(&t));
                        }
                        Err(e) => self.status = e.to_string(),
                    }
                }
            }
        });
        if self.prefs.pals.is_empty() {
            ui.weak("저장한 팔레트가 없어요. 이 컴퓨터에 남아요.");
        }
        let mut del = None;
        let mut changed = false;
        let pals = self.prefs.pals.clone();
        for (pi, p) in pals.iter().enumerate() {
            ui.horizontal(|ui| {
                let mut name = p.name.clone();
                if ui.add(egui::TextEdit::singleline(&mut name).desired_width(120.0)).changed() {
                    self.prefs.pals[pi].name = name.chars().take(24).collect();
                    changed = true;
                }
                if ui.small_button("쓰기").on_hover_text("지금 팔레트로").clicked() {
                    self.palette = p.colors.iter().filter_map(|h| color::unhex(h)).collect();
                    self.preset = usize::MAX;
                }
                if ui.small_button("내보내기").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("hex", &["hex"])
                        .set_file_name(format!("{}.hex", p.name))
                        .save_file()
                    {
                        let body: String = p.colors.iter().map(|h| format!("{}\n", h.trim_start_matches('#'))).collect();
                        self.status = match std::fs::write(&path, body) {
                            Ok(()) => format!("내보냈어요: {}", path.display()),
                            Err(e) => e.to_string(),
                        };
                    }
                }
                if ui.small_button("지우기").clicked() {
                    del = Some(pi);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                for h in &p.colors {
                    if let Some(c) = color::unhex(h) {
                        self.swatch_btn(ui, c, 16.0, false);
                    }
                }
            });
        }
        if let Some(i) = del {
            self.prefs.pals.remove(i);
            changed = true;
        }
        if changed {
            self.prefs.save();
        }
    }

    fn add_pal(&mut self, name: String, cols: Vec<String>) {
        let mut seen = vec![];
        for c in cols {
            let c = c.to_lowercase();
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        seen.truncate(256);
        if seen.is_empty() {
            self.status = "색이 없어요".into();
            return;
        }
        self.status = format!("팔레트 '{}'을 저장했어요 ({}색)", name, seen.len());
        self.prefs.pals.push(NamedPal {
            name: name.chars().take(24).collect(),
            colors: seen,
        });
        self.prefs.save();
    }
}

fn hs_changed_discrete(a: &HueShift, b: &HueShift) -> bool {
    a.n != b.n || *b == HueShift::default() && a != b
}

/// .hex(한 줄에 한 색) · .gpl(GIMP) · .txt
pub(super) fn parse_palette(t: &str) -> Vec<String> {
    let mut cols = vec![];
    for line in t.lines() {
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        let lower = s.to_lowercase();
        if lower.starts_with("gimp") || lower.starts_with("name") || lower.starts_with("columns") {
            continue;
        }
        let h = s.trim_start_matches('#');
        if h.len() >= 6
            && h[..6].chars().all(|c| c.is_ascii_hexdigit())
            && h.get(6..7).is_none_or(|c| !c.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            cols.push(format!("#{}", h[..6].to_lowercase()));
            continue;
        }
        if s.starts_with('#') {
            continue;
        }
        let nums: Vec<u8> = s.split_whitespace().take(3).filter_map(|v| v.parse().ok()).collect();
        if nums.len() == 3 {
            cols.push(color::hex([nums[0], nums[1], nums[2], 255]));
        }
    }
    cols
}
