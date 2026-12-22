//! 이미지 → 도트 변환 화면: 불러오기 창(크기·변환/그대로·넣을 곳, 미리보기)과 '이미지 변환' 패널(설정을 바꾸면 바로 다시 변환).

use super::*;
use crate::convert::{self, ConvSettings, Src};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ImpDest {
    NewWork,
    ReplaceBase,
    NewLayer,
}

pub(super) struct Import {
    pub src: Arc<Src>,
    pub name: String,
    pub w: usize,
    pub h: usize,
    pub s: ConvSettings,
    pub dest: ImpDest,
    pub tex: Option<TextureHandle>,
    pub dirty: bool,
    pub info: String,
}

impl Import {
    pub fn new(src: Src, name: String, cur: &ConvSettings, cur_w: usize, cur_h: usize) -> Self {
        let mut s = cur.clone();
        let dot = convert::looks_dot(&src, &s);
        s.raw = dot;
        let f = convert::dot_f(&src);
        let (w, h) = if dot {
            // 도트 그림이면 원본 크기(키운 도트는 원래 크기)
            (src.w / f, src.h / f)
        } else {
            (cur_w.max(cur_h).max(32), cur_w.max(cur_h).max(32))
        };
        let (w, h) = (w.clamp(1, MAX_W), h.clamp(1, MAX_H));
        Self {
            src: Arc::new(src),
            name,
            w,
            h,
            s,
            dest: ImpDest::NewWork,
            tex: None,
            dirty: true,
            info: String::new(),
        }
    }
}

impl DotApp {
    pub(super) fn begin_import(&mut self, p: &std::path::Path) {
        match doc::load_src(p) {
            Ok(src) => {
                let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("그림").to_string();
                let imp = Import::new(src, name, &self.doc.conv, self.doc.w, self.doc.h);
                self.dialog = Dialog::Import(Box::new(imp));
            }
            Err(e) => self.status = e,
        }
    }

    pub(super) fn import_window(&mut self, ctx: &egui::Context, imp: &mut Import) -> bool {
        let mut close = false;
        let mut apply = false;
        egui::Window::new("이미지 불러오기")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let before = (imp.w, imp.h, imp.s.clone());
                ui.label(format!("{} — 원본 {}×{}", imp.name, imp.src.w, imp.src.h));
                ui.horizontal(|ui| {
                    ui.label("넣을 곳");
                    ui.selectable_value(&mut imp.dest, ImpDest::NewWork, "새 작업");
                    ui.selectable_value(&mut imp.dest, ImpDest::ReplaceBase, "지금 작업 바탕 바꾸기");
                    ui.selectable_value(&mut imp.dest, ImpDest::NewLayer, "지금 작업에 새 레이어로");
                });
                if imp.dest != ImpDest::NewWork {
                    imp.w = self.doc.w;
                    imp.h = self.doc.h;
                    ui.weak(format!("캔버스 {}×{} 그대로", imp.w, imp.h));
                } else {
                    ui.horizontal(|ui| {
                        ui.label("캔버스 크기");
                        for n in [32, 64, 128] {
                            if ui.selectable_label(imp.w == n && imp.h == n, format!("{n}×{n}")).clicked() {
                                imp.w = n;
                                imp.h = n;
                            }
                        }
                        let f = convert::dot_f(&imp.src);
                        let (ow, oh) = ((imp.src.w / f).min(MAX_W), (imp.src.h / f).min(MAX_H));
                        if ui
                            .selectable_label(imp.w == ow && imp.h == oh, format!("원본 크기 {ow}×{oh}"))
                            .clicked()
                        {
                            imp.w = ow;
                            imp.h = oh;
                        }
                    });
                    size_fields(ui, &mut imp.w, &mut imp.h);
                }
                ui.horizontal(|ui| {
                    ui.radio_value(&mut imp.s.raw, false, "도트로 변환");
                    ui.radio_value(&mut imp.s.raw, true, "이미 도트 그림이에요 (그대로 쓰기)");
                });
                if imp.s.raw {
                    ui.checkbox(&mut imp.s.exact, "1:1 그대로 열기 (여백·배경 지우기·반투명 처리 없이)");
                    if imp.s.exact {
                        ui.checkbox(&mut imp.s.ex_place, "크기가 달라도 기준점에 맞춰 1:1로 놓기");
                        if imp.s.ex_place {
                            anchor_grid(ui, &mut imp.s.ex_a);
                        }
                    }
                    ui.checkbox(&mut imp.s.raw_fx, "도트에도 색 줄이기·보정 쓰기");
                }
                ui.checkbox(&mut imp.s.bg, "배경 지우기");
                if (imp.w, imp.h, imp.s.clone()) != before {
                    imp.dirty = true;
                }
                if imp.dirty {
                    imp.dirty = false;
                    let (out, info) = convert::convert(&imp.s, &imp.src, imp.w.max(1), imp.h.max(1));
                    imp.info = conv_summary(&info);
                    let img = egui::ColorImage::new([imp.w.max(1), imp.h.max(1)], out.iter().map(|p| c32(*p)).collect());
                    imp.tex = Some(ctx.load_texture("import-preview", img, TextureOptions::NEAREST));
                }
                ui.separator();
                ui.horizontal(|ui| {
                    let src_tex = ctx.load_texture(
                        "import-src",
                        egui::ColorImage::from_rgba_unmultiplied([imp.src.w, imp.src.h], &imp.src.data),
                        TextureOptions::LINEAR,
                    );
                    for (t, lbl) in [(Some(&src_tex), "원본"), (imp.tex.as_ref(), "결과")] {
                        ui.vertical(|ui| {
                            ui.label(lbl);
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(220.0), Sense::hover());
                            ui.painter().rect_filled(r, 0.0, Color32::from_gray(225));
                            if let Some(t) = t {
                                let [tw, th] = t.resolution();
                                let k = (220.0 / tw as f32).min(220.0 / th as f32);
                                let rr = Rect::from_center_size(r.center(), Vec2::new(tw as f32, th as f32) * k);
                                ui.painter()
                                    .image(t.id(), rr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                            }
                        });
                    }
                });
                ui.weak(&imp.info);
                ui.horizontal(|ui| {
                    if ui.button("불러오기").clicked() {
                        apply = true;
                    }
                    if ui.button("취소").clicked() {
                        close = true;
                    }
                });
            });
        let (esc, enter) = dialog_keys(ctx);
        close |= esc;
        if apply || enter {
            close = self.finish_import(imp);
        }
        close
    }

    fn finish_import(&mut self, imp: &Import) -> bool {
        match imp.dest {
            ImpDest::NewWork => {
                if !self.ok_to_leave() {
                    return false;
                }
                let mut d = Document::new(imp.w, imp.h);
                d.layers.clear();
                d.active = 0;
                d.conv = imp.s.clone();
                d.source = Some(imp.src.clone());
                d.source_name = imp.name.clone();
                d.base_index();
                d.active = 0;
                d.run_conversion();
                d.refresh_outline();
                self.status = format!("불러왔어요: {} → {}×{}. {}", imp.name, imp.w, imp.h, conv_summary(&d.conv_info));
                self.replace_doc(d, None);
                // 아직 어디에도 저장하지 않은 그림이에요
                self.doc.dirty = true;
                self.open_conv = true;
            }
            ImpDest::ReplaceBase => {
                self.doc.commit_floating();
                self.doc.checkpoint("원본 바꾸기");
                self.doc.conv = imp.s.clone();
                self.doc.source = Some(imp.src.clone());
                self.doc.source_name = imp.name.clone();
                let bi = self.doc.base_index();
                // 원본을 바꾸면 손본 칸은 버려요
                self.doc.layers[bi].conv_base = None;
                self.doc.layers[bi].px = Arc::new(vec![CLEAR; self.doc.w * self.doc.h]);
                self.doc.run_conversion();
                self.status = format!("바탕을 바꿨어요: {}", imp.name);
            }
            ImpDest::NewLayer => {
                let (out, _) = convert::convert(&imp.s, &imp.src, self.doc.w, self.doc.h);
                self.doc.add_layer();
                let a = self.doc.active;
                self.doc.layers[a].name = imp.name.clone();
                self.doc.layers[a].px = Arc::new(out);
                self.status = format!("새 레이어로 넣었어요: {}", imp.name);
            }
        }
        true
    }

    /// 오른쪽 패널 '이미지 변환'
    pub(super) fn convert_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("이미지 열기…").clicked() {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("이미지", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
                    .pick_file()
                {
                    self.begin_import(&p);
                }
            }
            if self.doc.source.is_some() && ui.button("다시 변환").clicked() {
                self.doc.checkpoint("다시 변환");
                self.doc.run_conversion();
            }
            if ui.button("예시 이미지로").on_hover_text("연습용 예시 그림을 불러와요").clicked() {
                let imp = Import::new(doc::sample_src(), "chibi".into(), &self.doc.conv, self.doc.w, self.doc.h);
                self.dialog = Dialog::Import(Box::new(imp));
            }
            if ui.button("설정 처음으로").clicked() {
                let raw = self.doc.conv.raw;
                self.doc.checkpoint("변환 설정");
                self.doc.conv = ConvSettings { raw, ..Default::default() };
                self.doc.run_conversion();
            }
        });
        if self.doc.source.is_none() {
            ui.weak("원본 이미지를 열면 칸에 맞춰 도트로 바꿔요. 설정을 바꾸면 바로 다시 변환되고, 손본 칸은 그대로 남아요.");
        } else {
            ui.weak(format!("원본: {} · {}", self.doc.source_name, conv_summary(&self.doc.conv_info)));
            let n = self.doc.edit_count();
            if n > 0 {
                ui.horizontal(|ui| {
                    ui.weak(format!("손본 칸 {n}개"));
                    if ui.small_button("손본 칸 지우기").clicked() {
                        self.doc.clear_edits();
                    }
                });
            }
        }
        let before = self.doc.conv.clone();
        let s = &mut self.doc.conv;
        let has_src = self.doc.source.is_some();
        ui.add_enabled_ui(has_src, |ui| {
            ui.checkbox(&mut s.raw, "이미 도트 그림이에요 (변환 없이 그대로 쓰기)");
            if s.raw {
                ui.checkbox(&mut s.exact, "1:1 그대로 열기");
                if s.exact {
                    ui.checkbox(&mut s.ex_place, "크기가 달라도 기준점에 맞춰 놓기");
                    if s.ex_place {
                        anchor_grid(ui, &mut s.ex_a);
                    }
                }
                ui.checkbox(&mut s.raw_fx, "도트에도 색 줄이기·보정 쓰기");
                ui.checkbox(&mut s.raw_clean, "혼자 떨어진 점 지우기");
            }
            egui::CollapsingHeader::new("배경 지우기").default_open(false).show(ui, |ui| {
                ui.checkbox(&mut s.bg, "배경 지우기");
                ui.add(egui::Slider::new(&mut s.tol, 0..=120).text("허용 오차"));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut s.bg_mode, "edge".into(), "가장자리와 이어진 곳만");
                    ui.radio_value(&mut s.bg_mode, "all".into(), "같은 색 전부");
                });
            });
            egui::CollapsingHeader::new("칸에 맞추기").default_open(false).show(ui, |ui| {
                ui.add(egui::Slider::new(&mut s.pad, 0..=4).text("여백"));
                ui.horizontal(|ui| {
                    ui.label("세로 위치");
                    ui.radio_value(&mut s.align, "bottom".into(), "바닥에 붙이기");
                    ui.radio_value(&mut s.align, "center".into(), "가운데");
                });
                let raw = s.raw && !s.raw_fx;
                ui.add_enabled_ui(!raw, |ui| {
                    ui.label("한 칸의 색 고르기");
                    ui.horizontal_wrapped(|ui| {
                        for (k, n) in [("mode", "대표색"), ("edge", "윤곽 우선"), ("avg", "평균"), ("center", "가운데 점")] {
                            ui.radio_value(&mut s.method, k.into(), n);
                        }
                    });
                    ui.weak(method_hint(&s.method));
                    if s.method == "edge" {
                        ui.checkbox(&mut s.line_fix, "선 1칸으로 잇기");
                    }
                    ui.add(egui::Slider::new(&mut s.thr, 5..=95).text("칸을 채우는 기준 %"));
                });
            });
            egui::CollapsingHeader::new("색 정리").default_open(true).show(ui, |ui| {
                let raw = s.raw && !s.raw_fx;
                ui.add_enabled_ui(!raw, |ui| {
                    ui.horizontal(|ui| {
                        for (k, n) in [("legacy", "기존 기본값"), ("more", "색 수만 늘리기"), ("off", "보정 끔")] {
                            let mut t = s.clone();
                            crate::convert::apply_preset(&mut t, k);
                            let on = t.pal == s.pal && t.k == s.k && t.sat == s.sat && t.con == s.con && t.bri == s.bri
                                && (k != "off" || (s.dark_boost == 0 && !s.dark_uni && !s.line_fix));
                            if ui.selectable_label(on, n).clicked() {
                                crate::convert::apply_preset(s, k);
                            }
                        }
                    });
                    egui::ComboBox::from_id_salt("conv-pal")
                        .selected_text(pal_name(&s.pal))
                        .show_ui(ui, |ui| {
                            for k in ["auto", "mono", "gb", "pico", "sweetie", "none"] {
                                ui.selectable_value(&mut s.pal, k.into(), pal_name(k));
                            }
                        });
                    if s.pal == "auto" {
                        ui.add(egui::Slider::new(&mut s.k, 2..=32).text("색 개수"));
                    }
                    ui.add(egui::Slider::new(&mut s.sat, -50..=60).text("채도"));
                    ui.add(egui::Slider::new(&mut s.con, -40..=60).text("대비"));
                    ui.add(egui::Slider::new(&mut s.bri, -40..=40).text("밝기"));
                    ui.checkbox(&mut s.clean, "혼자 떨어진 점 지우기");
                });
                ui.add(egui::Slider::new(&mut s.merge, 0..=20).text("비슷한 색 합치기"));
                ui.add(egui::Slider::new(&mut s.dark_boost, 0..=100).text("가장 어두운 색 강조 %"));
                ui.checkbox(&mut s.dark_uni, "가장 어두운 색 하나로 맞추기");
            });
            egui::CollapsingHeader::new("선 다듬기 · 외곽선")
                .default_open(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("외곽선");
                        ui.radio_value(&mut s.outline, "none".into(), "없음");
                        ui.radio_value(&mut s.outline, "outer".into(), "바깥에 두르기");
                        ui.radio_value(&mut s.outline, "inner".into(), "안쪽 테두리");
                    });
                    if s.outline != "none" {
                        ui.horizontal(|ui| {
                            ui.label("굵기");
                            ui.radio_value(&mut s.ol_w, 1, "1칸");
                            ui.radio_value(&mut s.ol_w, 2, "2칸");
                            ui.label("모서리");
                            ui.radio_value(&mut s.ol_corner, 4, "비우기(둥글게)");
                            ui.radio_value(&mut s.ol_corner, 8, "채우기(각지게)");
                        });
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut s.ol_tone, "one".into(), "한 가지 색");
                            ui.radio_value(&mut s.ol_tone, "shade".into(), "옆 색을 어둡게");
                        });
                        if s.ol_tone == "one" {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut s.ol_auto, "가장 어두운 색 자동");
                                if !s.ol_auto {
                                    let mut c = c32(crate::color::unhex(&s.ol_color).unwrap_or([0, 0, 0, 255]));
                                    if ui.color_edit_button_srgba(&mut c).changed() {
                                        s.ol_color = crate::color::hex(px_of(c));
                                    }
                                }
                            });
                        } else {
                            ui.add(egui::Slider::new(&mut s.ol_dark, 1..=5).text("어둡기"));
                            ui.add(egui::Slider::new(&mut s.ol_sat, 0..=120).text("색 진하기 %"));
                            ui.horizontal(|ui| {
                                ui.label("색조");
                                ui.radio_value(&mut s.ol_hue, "cool".into(), "푸른 쪽");
                                ui.radio_value(&mut s.ol_hue, "none".into(), "그대로");
                                ui.radio_value(&mut s.ol_hue, "warm".into(), "붉은 쪽");
                            });
                        }
                        ui.checkbox(&mut s.ol_jag, "계단처럼 튀는 점 정리");
                    }
                    ui.checkbox(&mut s.ol_thin, "두 겹 선을 한 줄로");
                    ui.checkbox(&mut s.edge_col, "외곽에 튀는 색 정리");
                    ui.checkbox(&mut s.spike, "삐죽 튀어나온 점 지우기");
                });
        });
        if self.doc.conv != before {
            let only_outline = {
                let mut a = before.clone();
                let b = &self.doc.conv;
                a.outline = b.outline.clone();
                a.ol_w = b.ol_w;
                a.ol_corner = b.ol_corner;
                a.ol_tone = b.ol_tone.clone();
                a.ol_auto = b.ol_auto;
                a.ol_color = b.ol_color.clone();
                a.ol_dark = b.ol_dark;
                a.ol_sat = b.ol_sat;
                a.ol_hue = b.ol_hue.clone();
                a.ol_jag = b.ol_jag;
                a == *b
            };
            // 되돌리기 기록에는 바꾸기 전 설정이 남아야 해요
            let after = std::mem::replace(&mut self.doc.conv, before);
            self.doc.checkpoint_merged("변환 설정");
            self.doc.conv = after;
            if !only_outline {
                self.doc.run_conversion();
            }
            self.doc.outline_dirty = true;
        }
        if let Some(l) = self.doc.layers.iter().find(|l| l.role == Role::Outline) {
            let _ = l;
            if ui
                .button("외곽선을 그림에 합치기")
                .on_hover_text("외곽선 레이어를 고른 레이어에 찍고 외곽선 설정을 '없음'으로")
                .clicked()
            {
                self.doc.bake_outline();
            }
        }
    }
}

pub(super) fn anchor_grid(ui: &mut egui::Ui, a: &mut [i32; 2]) {
    egui::Grid::new(ui.next_auto_id()).spacing(Vec2::splat(2.0)).show(ui, |ui| {
        for yy in 0..3 {
            for xx in 0..3 {
                let on = a[0] == xx && a[1] == yy;
                if ui.selectable_label(on, if on { "●" } else { "○" }).clicked() {
                    *a = [xx, yy];
                }
            }
            ui.end_row();
        }
    });
}

fn pal_name(k: &str) -> &'static str {
    match k {
        "auto" => "자동으로 색 줄이기",
        "mono" => "흑백 2색",
        "gb" => "게임보이 4색",
        "pico" => "PICO-8 16색",
        "sweetie" => "Sweetie 16색",
        _ => "줄이지 않기",
    }
}

fn method_hint(m: &str) -> &'static str {
    match m {
        "mode" => "칸 안에서 가장 많이 쓰인 색을 골라요. 면이 깔끔해요.",
        "edge" => "칸에 어두운 선이 걸쳐 있으면 그 선을 남겨요. 그림 외곽선을 살릴 때 좋아요.",
        "avg" => "칸 색을 섞어요. 사진에 부드럽지만 흐릿해질 수 있어요.",
        _ => "칸 한가운데 점의 색을 그대로 써요. 원본이 이미 도트일 때 좋아요.",
    }
}

pub(super) fn conv_summary(i: &convert::ConvInfo) -> String {
    if i.empty {
        return "그림을 찾지 못했어요(배경 지우기 허용 오차를 낮춰 보세요)".into();
    }
    let mut s = format!("색 {}개", i.colors);
    if i.exact > 0 {
        s += &format!(
            " · 1:1로 그대로 옮겼어요{}",
            if i.exact > 1 {
                format!(" ({}배로 키운 도트를 되돌림)", i.exact)
            } else {
                String::new()
            }
        );
    } else if let Some(r) = i.raw {
        s += &format!(" · 도트 {}×{}", r.cw, r.ch);
        if r.f > 1 {
            s += &format!(" ({}배로 키운 그림을 원래 크기로)", r.f);
        }
        if r.shrunk {
            s += " · 칸보다 커서 줄였어요";
        } else if r.tight {
            s += " · 여백만 줄였어요";
        }
    } else if i.line_fit {
        s += " · 선 1칸으로 이음";
    }
    if let Some((a, b)) = i.merge {
        s += &format!(" · 비슷한 색 합치기 {a}→{b}");
    }
    if i.bg_transparent {
        s += " · 배경이 이미 투명";
    }
    s
}
