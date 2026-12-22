//! 레이어 패널: 목록(묶음 머리줄·딱지), 고른 레이어 설정(불투명도·섞기·아래 모양 안에만·빈칸 잠금·가리개·묶기), 모디파이어.

use super::*;
use crate::layers::{self, Blend, ModKind, Modifier};

impl DotApp {
    pub(super) fn layer_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button(ic(Icon::Plus)).on_hover_text("새 레이어").clicked() {
                self.doc.add_layer();
            }
            if ui.button(ic(Icon::Copy)).on_hover_text("복제").clicked() {
                self.doc.dup_layer();
            }
            if ui.button(ic(Icon::Up)).on_hover_text("위로").clicked() {
                self.doc.move_layer(true);
            }
            if ui.button(ic(Icon::Down)).on_hover_text("아래로").clicked() {
                self.doc.move_layer(false);
            }
            if ui.button(ic(Icon::MergeDown)).on_hover_text("아래로 합치기").clicked() {
                self.doc.merge_down();
            }
            if ui.button(ic(Icon::Trash)).on_hover_text("지우기").clicked() {
                self.doc.del_layer();
            }
        });
        let mut vis_changed = false;
        let n = self.doc.layers.len();
        let mut seen_g: Vec<u32> = vec![];
        let mut select: Option<usize> = None;
        let mut ungroup: Option<u32> = None;
        for i in (0..n).rev() {
            // 묶음 머리줄
            if let Some(g) = self.doc.layers[i].group {
                if !seen_g.contains(&g) {
                    seen_g.push(g);
                    if let Some(gr) = self.doc.groups.iter_mut().find(|x| x.id == g) {
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(gr.visible, ic(if gr.visible { Icon::Eye } else { Icon::EyeOff }))
                                .on_hover_text("묶음 보임/숨김")
                                .clicked()
                            {
                                gr.visible = !gr.visible;
                                vis_changed = true;
                            }
                            icons::show(ui, Icon::Folder);
                            ui.add(egui::TextEdit::singleline(&mut gr.name).desired_width(110.0));
                            if layers::mods_on(&gr.mods) {
                                icons::show(ui, Icon::Fx).on_hover_text("모디파이어가 켜져 있어요");
                            }
                            if ui.small_button("묶음 풀기").clicked() {
                                ungroup = Some(g);
                            }
                        });
                    }
                }
            }
            let active = i == self.doc.active;
            ui.horizontal(|ui| {
                let l = &mut self.doc.layers[i];
                if l.group.is_some() {
                    ui.add_space(14.0);
                }
                if l.clip {
                    ui.weak("↳");
                }
                if ui
                    .selectable_label(l.visible, ic(if l.visible { Icon::Eye } else { Icon::EyeOff }))
                    .on_hover_text("보임/숨김")
                    .clicked()
                {
                    l.visible = !l.visible;
                    vis_changed = true;
                }
                if l.role == Role::Outline {
                    ui.add_enabled(false, egui::Button::new("외곽선 (자동)").min_size(Vec2::new(130.0, 0.0)))
                        .on_disabled_hover_text("외곽선 설정으로 자동으로 생겨요. '그림에 합치기'로 굳힐 수 있어요.");
                    if ui.small_button("그림에 합치기").clicked() {
                        select = Some(usize::MAX);
                    }
                    return;
                }
                let mut name = l.name.clone();
                if l.role == Role::Base {
                    name += " ·바탕";
                }
                if ui
                    .add(egui::Button::new(name).selected(active).min_size(Vec2::new(130.0, 0.0)))
                    .clicked()
                    && !active
                {
                    select = Some(i);
                }
                let mut tags = vec![];
                if l.opacity < 1.0 {
                    tags.push(format!("{}%", (l.opacity * 100.0).round()));
                }
                if l.blend != Blend::Normal {
                    tags.push(l.blend.short().to_string());
                }
                if l.alpha_lock {
                    icons::show(ui, Icon::Lock).on_hover_text("빈칸 잠금");
                }
                let mc = l.mask_count();
                if mc > 0 {
                    tags.push(format!("가림 {mc}"));
                }
                if layers::mods_on(&l.mods) {
                    icons::show(ui, Icon::Fx).on_hover_text("모디파이어가 켜져 있어요");
                    tags.push(l.mods.iter().filter(|m| m.on).map(|m| m.name()).collect::<Vec<_>>().join("+"));
                }
                if !tags.is_empty() {
                    ui.weak(tags.join(" · "));
                }
            });
        }
        match select {
            Some(usize::MAX) => self.doc.bake_outline(),
            Some(i) => {
                self.doc.commit_floating();
                self.doc.active = i;
                self.mask_edit = false;
            }
            None => {}
        }
        if let Some(g) = ungroup {
            self.doc.ungroup_all(g);
        }
        if vis_changed {
            self.doc.changed = true;
            self.doc.dirty = true;
            self.doc.outline_dirty = true;
        }
        self.vec_layer_buttons(ui);
        ui.separator();
        self.layer_props(ui);
        self.vec_layer_panel(ui);
        ui.separator();
        egui::CollapsingHeader::new("모디파이어 (비파괴)")
            .default_open(false)
            .show(ui, |ui| self.mods_panel(ui));
    }

    fn layer_props(&mut self, ui: &mut egui::Ui) {
        let a = self.doc.active;
        let before = {
            let l = &self.doc.layers[a];
            (l.opacity, l.blend, l.clip, l.alpha_lock)
        };
        let l = &mut self.doc.layers[a];
        ui.horizontal(|ui| {
            ui.label("이름");
            ui.text_edit_singleline(&mut l.name);
        });
        let mut op = (l.opacity * 100.0).round() as i32;
        if ui.add(egui::Slider::new(&mut op, 0..=100).text("불투명도 %")).changed() {
            l.opacity = op as f32 / 100.0;
        }
        egui::ComboBox::from_label("섞는 방식")
            .selected_text(l.blend.name())
            .show_ui(ui, |ui| {
                for b in Blend::ALL {
                    ui.selectable_value(&mut l.blend, b, b.name());
                }
            });
        ui.checkbox(&mut l.clip, "아래 모양 안에만 (바로 아래 레이어에 칠한 칸 안에서만 보여요)");
        ui.checkbox(&mut l.alpha_lock, "빈칸 잠금 (칠한 칸의 색만 바꿔요)");
        let after = (l.opacity, l.blend, l.clip, l.alpha_lock);
        if after != before {
            // 되돌리기에는 바꾸기 전 값이 남아야 해요
            let l = &mut self.doc.layers[a];
            (l.opacity, l.blend, l.clip, l.alpha_lock) = before;
            self.doc.checkpoint_merged("레이어 설정");
            let l = &mut self.doc.layers[a];
            (l.opacity, l.blend, l.clip, l.alpha_lock) = after;
        }
        ui.horizontal(|ui| {
            if ui
                .checkbox(&mut self.mask_edit, "가리기 편집")
                .on_hover_text("지우개로 가리고 연필로 다시 보여요. 칸은 지워지지 않아요")
                .changed()
            {
                self.status = if self.mask_edit {
                    "가리기 편집: 지우개 = 가리기, 연필 = 다시 보이기".into()
                } else {
                    "가리기 편집을 껐어요".into()
                };
            }
            let mc = self.doc.layers[a].mask_count();
            if mc > 0 {
                ui.weak(format!("가린 칸 {mc}개"));
                if ui.small_button("가리기 지우기").clicked() {
                    self.doc.mask_clear();
                }
                if ui.small_button("가리기 적용").on_hover_text("가린 칸을 정말 지워요").clicked() {
                    self.doc.mask_apply();
                }
            }
        });
        ui.horizontal(|ui| {
            let can_group = a > 0 && self.doc.layers[a - 1].role != Role::Outline;
            if ui.add_enabled(can_group, egui::Button::new("아래 레이어와 묶기")).clicked() {
                self.doc.group_with_below();
            }
            if ui
                .add_enabled(self.doc.layers[a].group.is_some(), egui::Button::new("묶음에서 빼기"))
                .clicked()
            {
                self.doc.ungroup();
            }
        });
    }

    fn mods_panel(&mut self, ui: &mut egui::Ui) {
        let a = self.doc.active;
        let g = self.doc.layers[a].group;
        if g.is_some() {
            ui.horizontal(|ui| {
                ui.label("걸 곳");
                ui.selectable_value(&mut self.mod_group, false, "이 레이어");
                ui.selectable_value(&mut self.mod_group, true, "묶음 전체");
            });
        } else {
            self.mod_group = false;
        }
        let target_group = self.mod_group && g.is_some();
        let mut mods = if target_group {
            self.doc
                .groups
                .iter()
                .find(|x| Some(x.id) == g)
                .map(|x| x.mods.clone())
                .unwrap_or_default()
        } else {
            self.doc.layers[a].mods.clone()
        };
        let before = mods.clone();
        ui.weak(if target_group {
            "묶음 전체에 걸려요. 원본 칸은 그대로예요."
        } else {
            "이 레이어에 걸려요. 원본 칸은 그대로예요."
        });
        ui.horizontal(|ui| {
            if ui.button("+ 색 수정").clicked() {
                mods.push(Modifier::color());
            }
            if ui.button("+ 외곽선").clicked() {
                mods.push(Modifier::outline(self.primary));
            }
            if !target_group && ui.add_enabled(layers::mods_on(&mods), egui::Button::new("그림에 굽기")).clicked() {
                self.doc.bake_mods();
                mods = self.doc.layers[a].mods.clone();
            }
        });
        mods_edit(ui, &mut mods, self.primary, !target_group, "ly");
        if mods != before {
            self.doc.checkpoint_merged("모디파이어");
            if target_group {
                if let Some(gr) = self.doc.groups.iter_mut().find(|x| Some(x.id) == g) {
                    gr.mods = mods;
                }
            } else {
                self.doc.layers[a].mods = mods;
            }
        }
    }
}

/// 모디파이어 목록 고치기(그림 레이어·묶음·동작 레이어가 같이 써요)
pub(super) fn mods_edit(ui: &mut egui::Ui, mods: &mut Vec<Modifier>, primary: Px, show_rec: bool, salt: &str) {
        let mut action: Option<(usize, i32)> = None;
                for (k, m) in mods.iter_mut().enumerate() {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut m.on, "");
                    ui.strong(m.name());
                    if ui.small_button(ic(Icon::Up)).on_hover_text("먼저 적용").clicked() {
                        action = Some((k, -1));
                    }
                    if ui.small_button(ic(Icon::Down)).on_hover_text("나중에 적용").clicked() {
                        action = Some((k, 1));
                    }
                    if ui.small_button("빼기").clicked() {
                        action = Some((k, 0));
                    }
                });
                match m.t {
                    ModKind::Color => {
                        ui.add(egui::Slider::new(&mut m.h, -180..=180).text("색조 °"));
                        ui.add(egui::Slider::new(&mut m.s, -100..=100).text("채도"));
                        ui.add(egui::Slider::new(&mut m.l, -100..=100).text("명도"));
                        ui.add(egui::Slider::new(&mut m.c, -100..=100).text("대비"));
                        ui.add(egui::Slider::new(&mut m.o, 0..=100).text("불투명도 %"));
                        if show_rec {
                            ui.checkbox(&mut m.rec, "하위에도 적용 (위에 '아래 모양 안에만'으로 붙은 레이어까지)");
                        }
                    }
                    ModKind::Outline => {
                        ui.add(egui::Slider::new(&mut m.w, 1..=4).text("두께(칸)"));
                        ui.horizontal(|ui| {
                            let mut c = c32(crate::color::unhex(&m.col).unwrap_or([0, 0, 0, 255]));
                            if ui.color_edit_button_srgba(&mut c).changed() {
                                m.col = crate::color::hex(px_of(c));
                            }
                            if ui.small_button("주색 쓰기").clicked() {
                                m.col = crate::color::hex(primary);
                            }
                            egui::ComboBox::from_id_salt(("olpos", salt, k))
                                .selected_text(match m.pos.as_str() {
                                    "inner" => "안쪽",
                                    "center" => "가운데",
                                    _ => "바깥",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut m.pos, "outer".into(), "바깥");
                                    ui.selectable_value(&mut m.pos, "center".into(), "가운데");
                                    ui.selectable_value(&mut m.pos, "inner".into(), "안쪽");
                                });
                            ui.selectable_value(&mut m.cn, 4, "모서리 없이");
                            ui.selectable_value(&mut m.cn, 8, "모서리까지");
                        });
                    }
                }
            });
        }
        if let Some((k, d)) = action {
            if d == 0 {
                mods.remove(k);
            } else {
                let j = k as i32 + d;
                if j >= 0 && (j as usize) < mods.len() {
                    mods.swap(k, j as usize);
                }
            }
        }
        if mods.is_empty() {
            ui.weak("색 수정·외곽선을 더하면 원본을 바꾸지 않고 합성할 때만 얹혀요.");
        }
}
