//! Claude 연동: 켜기/끄기 창과, 받은 명령을 화면 스레드에서 실행하는 곳.

use super::*;
use crate::link::{self, Answer, Request, Server};
use crate::{draw, prefs};

#[derive(Default)]
pub(super) struct LinkState {
    srv: Option<Server>,
    /// 받아 두었지만 아직 못 한 명령(사용자가 그리는 중)
    wait: Option<Request>,
    win: bool,
    /// Claude 데스크톱에 등록돼 있는지(창을 열 때 확인)
    reg: bool,
    /// 방금 등록했으면 다시 켜라고 알려요
    just: bool,
    msg: String,
    last: Option<std::time::Instant>,
}

fn files() -> Option<(PathBuf, PathBuf)> {
    let f = prefs::config_file("link.json")?;
    Some((f.parent()?.to_path_buf(), f))
}

impl DotApp {
    /// 켤 때: 지난번에 연동을 켜 두었으면 다시 열어요. 다른 창이 쓰는 중이면 그대로 둬요.
    pub(super) fn link_resume(&mut self, ctx: &egui::Context) {
        if self.prefs.link_on && files().is_some_and(|(_, f)| !link::someone_else(&f)) {
            self.link_start(ctx);
        }
    }

    fn link_start(&mut self, ctx: &egui::Context) {
        let Some((dir, f)) = files() else { return };
        link::refresh_bridge(&dir);
        let c = ctx.clone();
        match Server::start(f, move || c.request_repaint()) {
            Ok(s) => {
                self.link.srv = Some(s);
                self.link.msg.clear();
            }
            Err(e) => self.link.msg = e,
        }
    }

    /// 받은 명령을 실행해요. 창이 최소화돼 있어도 불려요.
    pub(super) fn link_tick(&mut self, ctx: &egui::Context) {
        loop {
            let next = self.link.wait.take().or_else(|| self.link.srv.as_ref()?.rx.try_recv().ok());
            let Some(r) = next else { return };
            // 사용자가 그리거나 막대를 끄는 중이면 손을 뗄 때까지 기다려요
            if self.drag.is_some() || self.hs_sess.is_some() || ctx.input(|i| i.pointer.any_down()) {
                self.link.wait = Some(r);
                return;
            }
            if !r.take() {
                continue;
            }
            let a = match self.link_block(&r.tool) {
                Some(why) => Answer::err(why),
                None => draw::run(&mut self.doc, &r.tool, &r.args),
            };
            self.link.last = Some(std::time::Instant::now());
            if draw::edits(&r.tool) {
                self.status = format!("Claude · {}", a.text);
            }
            r.answer(a);
            ctx.request_repaint();
        }
    }

    /// 지금 그리면 안 되는 까닭
    fn link_block(&self, tool: &str) -> Option<&'static str> {
        if !draw::edits(tool) {
            return None;
        }
        if self.an.mode != anim_ui::Mode::Draw {
            return Some("그리기 화면에서만 그릴 수 있어요. 사용자에게 도트 공방에서 '그리기'를 눌러 달라고 하세요");
        }
        if !matches!(self.dialog, Dialog::None) || self.adj.is_some() || self.dz.is_some() || self.fx_blocks().is_some() {
            return Some("도트 공방에 창이 열려 있어서 그리지 않았어요. 사용자에게 열린 창을 닫아 달라고 하세요");
        }
        None
    }

    pub(super) fn link_button(&mut self, ui: &mut egui::Ui) {
        let on = self.link.srv.is_some();
        let t = egui::RichText::new(if on { "Claude 연동 켜짐" } else { "Claude 연동" });
        let t = if on { t.color(Color32::from_rgb(0x7f, 0xd1, 0x8b)).strong() } else { t };
        if ui.button(t).on_hover_text("Claude가 이 그림을 보고 바로 그릴 수 있게 해요").clicked() {
            self.link.win = !self.link.win;
            self.link.reg = files().is_some_and(|(d, f)| link::registered(&d, &f));
        }
    }

    pub(super) fn link_window(&mut self, ctx: &egui::Context) {
        let mut open = self.link.win;
        egui::Window::new("Claude 연동").open(&mut open).collapsible(false).resizable(false).default_width(340.0).default_pos([110.0, 96.0]).show(ctx, |ui| {
            let on = self.link.srv.is_some();
            ui.horizontal(|ui| {
                if ui.button(if on { "연동 끄기" } else { "연동 켜기" }).clicked() {
                    if on {
                        self.link.srv = None;
                        self.link.wait = None;
                    } else {
                        self.link_start(ctx);
                    }
                    self.prefs.link_on = self.link.srv.is_some();
                    self.prefs.save();
                }
                ui.label(match (self.link.srv.is_some(), self.link.last) {
                    (false, _) => "꺼져 있어요",
                    (true, None) => "켜져 있어요. Claude의 명령을 기다려요",
                    (true, Some(_)) => "켜져 있어요. Claude와 연결됐어요",
                });
            });
            ui.weak("이 컴퓨터 안에서만 열려요. 켜 두면 Claude가 그림을 보고 'Claude' 레이어에 그려요. Ctrl+Z로 되돌려요.");
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(if self.link.reg { "다시 등록" } else { "Claude 데스크톱에 등록" }).clicked() {
                    let r = files().ok_or_else(|| "설정 폴더를 찾지 못했어요".to_string()).and_then(|(d, f)| link::register(&d, &f));
                    self.link.just = r.is_ok();
                    self.link.reg = r.is_ok();
                    self.link.msg = r.err().unwrap_or_default();
                }
                ui.label(if self.link.reg { "등록돼 있어요" } else { "처음 한 번만 하면 돼요" });
            });
            if self.link.just {
                ui.strong("Claude 데스크톱을 완전히 끝냈다가(작업 표시줄 오른쪽 아이콘 → 종료) 다시 켜세요.");
            }
            if !self.link.msg.is_empty() {
                ui.colored_label(ui.visuals().warn_fg_color, &self.link.msg);
            }
        });
        self.link.win = open;
    }
}
