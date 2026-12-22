//! 화면과 입력: 위 메뉴·도구 옵션 줄 / 왼쪽 도구 상자 / 가운데 캔버스 / 오른쪽 패널(미리보기·색·레이어) / 아래 상태 줄.

use crate::color::{self, Px, CLEAR};
use crate::doc::Role;
use crate::doc::{self, Document, Floating, Selection, MAX_H, MAX_W, PROJECT_EXT};
use crate::ops::{self, Pattern};
use egui::{Color32, Key, PointerButton, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};
use std::collections::HashSet;
use std::path::PathBuf;

mod anim_ui;
mod apaint_ui;
mod color_ui;
mod conv_ui;
mod layer_ui;
mod link_ui;
mod fx_ui;
mod icons;
mod tools_ui;
mod vec_ui;
mod space_ui;
use conv_ui::Import;
use icons::{ic, Icon};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Hand,
    Pencil,
    Eraser,
    Fill,
    Line,
    Rect,
    Ellipse,
    Picker,
    Select,
    Lasso,
    Wand,
    Shade,
    Swap,
    Reduce,
    Smudge,
    Grad,
    VPen,
    VBrush,
    VSel,
    VShape,
}

impl Tool {
    pub const ALL: [Tool; 20] = [
        Tool::Hand,
        Tool::Pencil,
        Tool::Eraser,
        Tool::Fill,
        Tool::Line,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Picker,
        Tool::Select,
        Tool::Lasso,
        Tool::Wand,
        Tool::Shade,
        Tool::Swap,
        Tool::Reduce,
        Tool::Smudge,
        Tool::Grad,
        Tool::VPen,
        Tool::VBrush,
        Tool::VSel,
        Tool::VShape,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Tool::Hand => "손",
            Tool::Pencil => "연필",
            Tool::Eraser => "지우개",
            Tool::Fill => "채우기",
            Tool::Line => "직선",
            Tool::Rect => "사각형",
            Tool::Ellipse => "원",
            Tool::Picker => "스포이드",
            Tool::Select => "사각 선택",
            Tool::Lasso => "올가미",
            Tool::Wand => "마술봉",
            Tool::Shade => "명암 붓",
            Tool::Swap => "색 바꾸기",
            Tool::Reduce => "색 줄이기 붓",
            Tool::Smudge => "문지르기",
            Tool::Grad => "그라데이션",
            Tool::VPen => "벡터 펜",
            Tool::VBrush => "벡터 붓",
            Tool::VSel => "선 고르기",
            Tool::VShape => "벡터 도형",
        }
    }
    fn icon(self) -> Icon {
        match self {
            Tool::Hand => Icon::Hand,
            Tool::Pencil => Icon::Pencil,
            Tool::Eraser => Icon::Eraser,
            Tool::Fill => Icon::Fill,
            Tool::Line => Icon::Line,
            Tool::Rect => Icon::Rect,
            Tool::Ellipse => Icon::Ellipse,
            Tool::Picker => Icon::Picker,
            Tool::Select => Icon::Select,
            Tool::Lasso => Icon::Lasso,
            Tool::Wand => Icon::Wand,
            Tool::Shade => Icon::Shade,
            Tool::Swap => Icon::Recolor,
            Tool::Reduce => Icon::Reduce,
            Tool::Smudge => Icon::Smudge,
            Tool::Grad => Icon::Grad,
            Tool::VPen => Icon::VPen,
            Tool::VBrush => Icon::VBrush,
            Tool::VSel => Icon::VSel,
            Tool::VShape => Icon::VShape,
        }
    }
    pub fn key(self) -> Key {
        match self {
            Tool::Hand => Key::H,
            Tool::Pencil => Key::B,
            Tool::Eraser => Key::E,
            Tool::Fill => Key::G,
            Tool::Line => Key::L,
            Tool::Rect => Key::U,
            Tool::Ellipse => Key::C,
            Tool::Picker => Key::I,
            Tool::Select => Key::M,
            Tool::Lasso => Key::Q,
            Tool::Wand => Key::W,
            Tool::Shade => Key::K,
            Tool::Swap => Key::R,
            Tool::Reduce => Key::D,
            Tool::Smudge => Key::S,
            Tool::Grad => Key::J,
            Tool::VPen => Key::P,
            Tool::VBrush => Key::Y,
            Tool::VSel => Key::A,
            Tool::VShape => Key::O,
        }
    }
    fn is_brush(self) -> bool {
        matches!(self, Tool::Pencil | Tool::Eraser | Tool::Shade)
    }
    fn is_shape(self) -> bool {
        matches!(self, Tool::Line | Tool::Rect | Tool::Ellipse)
    }
    pub fn is_vec(self) -> bool {
        matches!(self, Tool::VPen | Tool::VBrush | Tool::VSel | Tool::VShape)
    }
    /// 벡터 레이어에서 못 쓰는 칸 도구
    fn edits_px(self) -> bool {
        matches!(
            self,
            Tool::Pencil
                | Tool::Eraser
                | Tool::Shade
                | Tool::Fill
                | Tool::Line
                | Tool::Rect
                | Tool::Ellipse
                | Tool::Swap
                | Tool::Reduce
                | Tool::Smudge
                | Tool::Grad
        )
    }
    fn is_sel(self) -> bool {
        matches!(self, Tool::Select | Tool::Lasso | Tool::Wand)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SelMode {
    New,
    Add,
    Sub,
}

/// 지금 누르고 있는 동작
enum Drag {
    Paint {
        last: (i32, i32),
        color: Option<Px>,
        dir: i32,
        seen: HashSet<(i32, i32)>,
    },
    Shape {
        start: (i32, i32),
        end: (i32, i32),
        color: Px,
    },
    SelRect {
        start: (i32, i32),
        end: (i32, i32),
        start_pos: Pos2,
        mode: SelMode,
    },
    Lasso {
        pts: Vec<(i32, i32)>,
        mode: SelMode,
    },
    /// 색 줄이기 붓: 문지른 칸
    Reduce {
        mask: Vec<bool>,
        last: (i32, i32),
    },
    Smudge {
        st: Box<crate::edit::Smudge>,
        last: (i32, i32),
    },
    Grad {
        a: (i32, i32),
        b: (i32, i32),
    },
    Move {
        last: (i32, i32),
    },
    Pan,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bg {
    Checker,
    White,
    Night,
    Green,
}

impl Bg {
    fn colors(self) -> (Color32, Color32) {
        match self {
            Bg::Checker => (Color32::from_rgb(255, 255, 255), Color32::from_rgb(0xe8, 0xe2, 0xea)),
            Bg::White => (Color32::WHITE, Color32::WHITE),
            Bg::Night => (Color32::from_rgb(0x1d, 0x1a, 0x22), Color32::from_rgb(0x1d, 0x1a, 0x22)),
            Bg::Green => (Color32::from_rgb(0xc2, 0xce, 0xa3), Color32::from_rgb(0xc2, 0xce, 0xa3)),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Bg::Checker => "체크",
            Bg::White => "흰색",
            Bg::Night => "밤",
            Bg::Green => "연두",
        }
    }
}

enum Dialog {
    None,
    New { w: usize, h: usize },
    Resize { w: usize, h: usize, ax: usize, ay: usize },
    Scale { w: usize, h: usize, keep: bool },
    Export { scale: usize },
    Import(Box<Import>),
    Quit,
    View { o_vert: bool, p: usize },
    Keys { wait: Option<Tool> },
}

pub struct DotApp {
    doc: Document,
    path: Option<PathBuf>,
    tool: Tool,
    /// 스포이드 버튼으로 한 번만 찍고 돌아갈 도구
    back_tool: Option<Tool>,
    /// 왼쪽 '색 고르기' 창 (열림, 보조색을 고치는지)
    color_win: bool,
    color_win_sec: bool,
    primary: Px,
    secondary: Px,
    brush: i32,
    round: bool,
    pattern: Pattern,
    mirror_x: bool,
    mirror_y: bool,
    shape_fill: bool,
    fill_contig: bool,
    fill_tol: u8,
    wand_contig: bool,
    wand_tol: u8,
    zoom: f32,
    pan: Vec2,
    fit_next: bool,
    grid: bool,
    bg: Bg,
    preview_scale: usize,
    tex: Option<TextureHandle>,
    checker: Option<TextureHandle>,
    drag: Option<Drag>,
    hover: Option<(i32, i32)>,
    palette: Vec<Px>,
    preset: usize,
    used: Vec<(Px, usize)>,
    used_dirty: bool,
    clip: Option<Floating>,
    status: String,
    dialog: Dialog,
    allow_close: bool,
    title: String,
    mask_edit: bool,
    mod_group: bool,
    prefs: crate::prefs::Prefs,
    ramp_base: Px,
    hs_link: bool,
    hs_sess: Option<Vec<(usize, usize, i32)>>,
    /// 색 바꾸기 도구 미리보기: (칸, 기록 수, 바뀔 칸)
    swap_hover: Option<((i32, i32), usize, Vec<bool>)>,
    adj: Option<tools_ui::AdjSess>,
    dz: Option<tools_ui::DzSess>,
    pm: tools_ui::PalMerge,
    ref_tex: Option<(String, TextureHandle)>,
    an: anim_ui::AnimState,
    ap: apaint_ui::ApState,
    vt: vec_ui::VecState,
    ss: space_ui::SpaceState,
    fx: fx_ui::FxState,
    link: link_ui::LinkState,
    last_autosave: f64,
    /// 지금 그림의 자동 저장본이 디스크에 있는지
    autosaved: bool,
    /// 캔버스 위에 잠깐 띄우는 안내(왜 안 그려지는지 등)
    notice: Option<(String, std::time::Instant)>,
    /// 화면 배율(점 하나가 실제 몇 픽셀인지)과 아직 반영 못 한 작은 확대량
    ppp: f32,
    zoom_rest: f32,
    /// 켠 뒤 창 크기를 화면에 맞췄는지
    win_ready: bool,
    /// 켜자마자 최대화되면 그 크기에 그림을 다시 맞춰요
    win_grow: bool,
    /// 마지막으로 붓을 뗀 칸(Shift+클릭 직선의 시작)
    last_dot: Option<(i32, i32)>,
    /// 방금 이미지를 불러왔으면 '이미지 변환'을 한 번 펼쳐요
    open_conv: bool,
}

/// 창에서 누른 (Esc, Enter). 단추를 Tab 으로 골라 둔 상태의 Enter 는 그 단추 몫이에요.
fn dialog_keys(ctx: &egui::Context) -> (bool, bool) {
    let (esc, enter) = ctx.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
    (esc, enter && (!ctx.egui_wants_keyboard_input() || ctx.text_edit_focused()))
}

/// 확장자가 ext 가 아니면 뒤에 붙여요('a v1.2' 처럼 점이 든 이름도 그대로)
fn with_ext(p: PathBuf, ext: &str) -> PathBuf {
    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) {
        return p;
    }
    let mut s = p.into_os_string();
    s.push(".");
    s.push(ext);
    s.into()
}

const ZOOM_MIN: f32 = 0.05;
const ZOOM_MAX: f32 = 64.0;

/// 한 칸이 실제 화면에서 정수 픽셀이 되게 배율을 맞춰요(1픽셀보다 작으면 그대로).
fn snap_zoom(z: f32, ppp: f32) -> f32 {
    let p = (z * ppp).clamp(ZOOM_MIN, ZOOM_MAX * ppp);
    if p >= 1.0 {
        p.round() / ppp
    } else {
        p / ppp
    }
}

/// 한 단계 확대·축소. 정수 픽셀에 걸려 제자리에 머물지 않아요.
fn step_zoom(z: f32, ppp: f32, up: bool) -> f32 {
    let p = z * ppp;
    let n = if up {
        if p >= 1.0 {
            (p * 1.25).round().max(p.round() + 1.0)
        } else {
            (p * 1.25).min(1.0)
        }
    } else if p > 1.0 {
        (p * 0.8).round().min(p.round() - 1.0).max(1.0)
    } else {
        p * 0.8
    };
    snap_zoom(n / ppp, ppp)
}

fn c32(p: Px) -> Color32 {
    Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3])
}

fn px_of(c: Color32) -> Px {
    c.to_srgba_unmultiplied()
}

impl DotApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>) -> Self {
        // Windows 가 밝은 테마여도 늘 어두운 화면으로(제목 줄도)
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
        let mut app = Self {
            doc: Document::new(32, 32),
            path: None,
            tool: Tool::Pencil,
            back_tool: None,
            color_win: false,
            color_win_sec: false,
            primary: [0x29, 0x33, 0x1f, 255],
            secondary: [255, 255, 255, 255],
            brush: 1,
            round: false,
            pattern: Pattern::Full,
            mirror_x: false,
            mirror_y: false,
            shape_fill: false,
            fill_contig: true,
            fill_tol: 0,
            wand_contig: true,
            wand_tol: 0,
            zoom: 12.0,
            pan: Vec2::ZERO,
            fit_next: true,
            grid: true,
            bg: Bg::Checker,
            preview_scale: 2,
            tex: None,
            checker: None,
            drag: None,
            hover: None,
            palette: color::PRESETS[0].colors.iter().filter_map(|h| color::unhex(h)).collect(),
            preset: 0,
            used: vec![],
            used_dirty: true,
            clip: None,
            status: "새 32×32 캔버스".into(),
            dialog: Dialog::None,
            allow_close: false,
            title: String::new(),
            mask_edit: false,
            mod_group: false,
            prefs: crate::prefs::Prefs::load(),
            ramp_base: [0x29, 0x33, 0x1f, 255],
            hs_link: false,
            hs_sess: None,
            swap_hover: None,
            adj: None,
            dz: None,
            pm: Default::default(),
            ref_tex: None,
            an: Default::default(),
            ap: Default::default(),
            vt: Default::default(),
            ss: Default::default(),
            fx: Default::default(),
            link: Default::default(),
            last_autosave: 0.0,
            autosaved: false,
            notice: None,
            ppp: cc.egui_ctx.pixels_per_point(),
            zoom_rest: 1.0,
            win_ready: false,
            win_grow: false,
            last_dot: None,
            open_conv: false,
        };
        if let Some(p) = open {
            app.open_path(&p);
        } else {
            app.resume_last();
        }
        app.link_resume(&cc.egui_ctx);
        app
    }

    /// 도트 JSON / 골격 JSON 을 파일로 저장하거나 클립보드로 복사해요
    fn export_json(&mut self, rig: bool, copy: bool, ctx: &egui::Context) {
        if self.doc.outline_dirty {
            self.doc.refresh_outline();
        }
        let fin = self.doc.composite();
        let base = self.path.as_ref().and_then(|p| p.file_stem()).and_then(|s| s.to_str()).unwrap_or("dot").to_string();
        let text = if rig {
            if self.doc.anims.is_empty() {
                self.doc.anims = crate::anim::def_anims();
            }
            self.refresh_prep();
            let Some(p) = self.an.prep.as_ref() else { return };
            crate::animio::rig_json(p, &self.doc.anims, &fin)
        } else {
            crate::animio::sprite_json(&base, self.doc.w, self.doc.h, &fin)
        };
        if copy {
            ctx.copy_text(text);
            self.status = "JSON을 복사했어요".into();
            return;
        }
        let name = if rig { format!("{base}_rig.json") } else { format!("{base}.json") };
        if let Some(p) = rfd::FileDialog::new().set_file_name(&name).add_filter("JSON", &["json"]).save_file() {
            self.status = match std::fs::write(&p, text) {
                Ok(_) => format!("저장했어요: {}", p.display()),
                Err(e) => format!("저장하지 못했어요: {e}"),
            };
        }
    }

    // ---------- 파일 ----------
    fn replace_doc(&mut self, d: Document, path: Option<PathBuf>) {
        self.autosave_clear();
        self.doc = d;
        self.path = path;
        self.remember_file();
        self.last_dot = None;
        self.drag = None;
        self.fit_next = true;
        self.used_dirty = true;
        self.tex = None;
        self.ss = Default::default();
        self.anim_reset();
    }

    fn open_path(&mut self, p: &std::path::Path) {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if ext == PROJECT_EXT || ext == "json" {
            match Document::load_project(p) {
                Ok((d, pal)) => {
                    if !self.ok_to_leave() {
                        return;
                    }
                    self.status = format!("열었어요: {} ({}×{}, 레이어 {}개)", p.display(), d.w, d.h, d.layers.len());
                    if !pal.is_empty() {
                        self.palette = pal;
                    }
                    self.replace_doc(d, Some(p.to_path_buf()));
                    self.add_recent(p);
                }
                Err(e) => self.status = e,
            }
        } else {
            self.begin_import(p);
        }
    }

    fn file_open(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("작업·이미지", &[PROJECT_EXT, "png", "jpg", "jpeg", "gif", "bmp", "webp"])
            .add_filter("도트 공방 작업", &[PROJECT_EXT])
            .add_filter("이미지", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
            .pick_file()
        {
            self.open_path(&p);
        }
    }

    fn import_layer(&mut self) {
        let Some(p) = rfd::FileDialog::new()
            .add_filter("이미지", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
            .pick_file()
        else {
            return;
        };
        match doc::load_image(&p) {
            Ok((w, h, px)) => {
                // 캔버스에 맞춰 왼쪽 위부터 붙여요(남는 칸은 잘려요). 떠 있는 조각이라 바로 옮길 수 있어요.
                self.doc.add_layer();
                if let Some(l) = self.doc.layers.get_mut(self.doc.active) {
                    l.name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("이미지").to_string();
                }
                self.doc.floating = Some(Floating { w, h, px, x: 0, y: 0 });
                self.doc.changed = true;
                self.tool = Tool::Select;
                self.status = format!("새 레이어로 가져왔어요 ({w}×{h}). 끌어서 옮기고 Enter로 내려놓아요.");
            }
            Err(e) => self.status = e,
        }
    }

    fn save(&mut self, as_new: bool) -> bool {
        self.doc.commit_floating();
        let path = match (&self.path, as_new) {
            (Some(p), false) => p.clone(),
            (cur, _) => {
                let mut f = rfd::FileDialog::new().add_filter("도트 공방 작업", &[PROJECT_EXT]);
                let stem = cur.as_ref().and_then(|p| p.file_stem()).and_then(|s| s.to_str()).unwrap_or(match self.doc.source_name.as_str() {
                    "" => "작업",
                    n => n,
                });
                if let Some(d) = cur.as_ref().and_then(|p| p.parent()) {
                    f = f.set_directory(d);
                }
                match f.set_file_name(format!("{stem}.{PROJECT_EXT}")).save_file() {
                    Some(p) => with_ext(p, PROJECT_EXT),
                    None => return false,
                }
            }
        };
        match self.doc.save_project(&path, &self.palette) {
            Ok(()) => {
                self.status = format!("저장했어요: {}", path.display());
                self.add_recent(&path);
                self.path = Some(path);
                self.doc.dirty = false;
                self.remember_file();
                self.autosave_clear();
                true
            }
            Err(e) => {
                self.notice(format!("저장하지 못했어요: {e}"));
                false
            }
        }
    }

    fn export_png(&mut self, scale: usize) {
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("도트")
            .to_string();
        let name = if scale > 1 {
            format!("{stem}_x{scale}.png")
        } else {
            format!("{stem}.png")
        };
        if let Some(p) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name(name).save_file() {
            let p = with_ext(p, "png");
            self.doc.commit_floating();
            self.status = match self.doc.export_png(&p, scale) {
                Ok(()) => format!("PNG로 내보냈어요: {} ({}×{})", p.display(), self.doc.w * scale, self.doc.h * scale),
                Err(e) => format!("내보내지 못했어요: {e}"),
            };
        }
    }

    // ---------- 그리기 ----------
    fn mirrored(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
        let mut v = vec![(x, y)];
        if self.mirror_x {
            v.push((w - 1 - x, y));
        }
        if self.mirror_y {
            v.push((x, h - 1 - y));
        }
        if self.mirror_x && self.mirror_y {
            v.push((w - 1 - x, h - 1 - y));
        }
        v
    }

    fn brush_cells(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for (mx, my) in self.mirrored(x, y) {
            ops::stamp(mx, my, self.brush, self.round, &mut out);
        }
        out
    }

    fn dab(&mut self, x: i32, y: i32, color: Option<Px>, dir: i32, seen: &mut HashSet<(i32, i32)>) {
        for (cx, cy) in self.brush_cells(x, y) {
            if self.tool == Tool::Shade {
                // 한 번 끄는 동안 같은 칸은 한 번만 어둡게/밝게
                if !seen.insert((cx, cy)) {
                    continue;
                }
                let p = self.doc.get(cx, cy);
                if p[3] != 0 {
                    // 웹 shadeCell: 그 색의 명암 단계에서 한 칸 어둡게/밝게
                    let r = color::ramp_of(p, &self.prefs.hs);
                    let m = (r.len() - 1) / 2;
                    let c = r[(m as i32 + dir).clamp(0, r.len() as i32 - 1) as usize];
                    self.doc.put(cx, cy, [c[0], c[1], c[2], p[3]]);
                }
                continue;
            }
            if !self.pattern.hit(cx, cy) {
                continue;
            }
            if self.mask_edit {
                // 가리기 편집: 지우개 = 가리기, 연필 = 다시 보이기
                self.doc.set_mask(cx, cy, color.is_none());
                continue;
            }
            self.doc.put(cx, cy, color.unwrap_or(CLEAR));
        }
    }

    /// 직선 옵션: 2:1 아이소메트릭 (그리기·애니메이션 화면이 같이 써요)
    fn iso_opt(&mut self, ui: &mut egui::Ui) {
        if ui
            .checkbox(&mut self.prefs.line_iso, "2:1 아이소메트릭")
            .on_hover_text("가로·세로나 2칸에 1칸씩 가는 대각선에 붙어요. 상자·벽·바닥 모서리를 고른 계단으로 그려요")
            .changed()
        {
            self.prefs.save();
        }
    }

    fn shape_cells(&self, s: (i32, i32), e: (i32, i32), shift: bool) -> Vec<(i32, i32)> {
        let filled = self.shape_fill ^ shift;
        let mut e = e;
        let base = match self.tool {
            Tool::Line if self.prefs.line_iso && !shift => ops::iso_line(s.0, s.1, e.0, e.1),
            Tool::Line => {
                if shift {
                    // Shift: 가로·세로·45° 로 붙이기
                    let (dx, dy) = (e.0 - s.0, e.1 - s.1);
                    let (ax, ay) = (dx.abs(), dy.abs());
                    if ax > ay * 2 {
                        e.1 = s.1
                    } else if ay > ax * 2 {
                        e.0 = s.0
                    } else {
                        let m = ax.max(ay);
                        e = (s.0 + m * dx.signum(), s.1 + m * dy.signum());
                    }
                }
                ops::line(s.0, s.1, e.0, e.1)
            }
            Tool::Rect => ops::rect(s.0, s.1, e.0, e.1, filled),
            _ => ops::ellipse(s.0, s.1, e.0, e.1, filled),
        };
        let mut out = Vec::new();
        for (x, y) in base {
            if self.tool == Tool::Line && self.brush > 1 {
                for (mx, my) in self.mirrored(x, y) {
                    ops::stamp(mx, my, self.brush, self.round, &mut out);
                }
            } else {
                out.extend(self.mirrored(x, y));
            }
        }
        out
    }

    fn pick(&mut self, x: i32, y: i32, secondary: bool) {
        let Some(i) = self.doc.idx(x, y) else { return };
        let p = self
            .doc
            .composite_rect(i % self.doc.w, i / self.doc.w, i % self.doc.w, i / self.doc.w)[0];
        if p[3] == 0 {
            return;
        }
        if secondary {
            self.secondary = p
        } else {
            self.primary = p
        }
        self.status = format!("색을 골랐어요: {}", color::hex(p));
        self.back_tool = None;
        // 스포이드 도구로 한 번 찍으면 바로 연필로 (Alt+클릭은 쓰던 도구 그대로)
        if self.tool == Tool::Picker {
            self.tool = Tool::Pencil;
            self.status += " · 연필로 바꿨어요";
        }
    }

    fn fill(&mut self, x: i32, y: i32, c: Px) {
        let Some(i) = self.doc.idx(x, y) else { return };
        self.doc.commit_floating();
        let (w, h) = (self.doc.w, self.doc.h);
        let m = ops::region(&self.doc.layer().px, w, h, i % w, i / w, self.fill_tol, self.fill_contig);
        self.doc.checkpoint("채우기");
        for (j, on) in m.iter().enumerate() {
            let (cx, cy) = ((j % w) as i32, (j / w) as i32);
            if *on && self.pattern.hit(cx, cy) {
                self.doc.put(cx, cy, c);
            }
        }
    }

    fn apply_sel(&mut self, mask: Vec<bool>, mode: SelMode) {
        let w = self.doc.w;
        let mask = match (mode, &self.doc.sel) {
            (SelMode::Add, Some(s)) => s.mask.iter().zip(&mask).map(|(a, b)| *a || *b).collect(),
            (SelMode::Sub, Some(s)) => s.mask.iter().zip(&mask).map(|(a, b)| *a && !*b).collect(),
            (SelMode::Sub, None) => vec![false; mask.len()],
            _ => mask,
        };
        self.doc.sel = Selection::from_mask(mask, w);
    }

    fn sel_mode(m: &egui::Modifiers) -> SelMode {
        if m.alt {
            SelMode::Sub
        } else if m.shift {
            SelMode::Add
        } else {
            SelMode::New
        }
    }

    fn lasso_mask(&self, pts: &[(i32, i32)]) -> Vec<bool> {
        let (w, h) = (self.doc.w, self.doc.h);
        let mut m = vec![false; w * h];
        if pts.len() < 3 {
            return m;
        }
        let (mut y0, mut y1) = (i32::MAX, i32::MIN);
        for p in pts {
            y0 = y0.min(p.1);
            y1 = y1.max(p.1);
        }
        for y in y0.max(0)..=y1.min(h as i32 - 1) {
            let fy = y as f32 + 0.5;
            let mut xs = vec![];
            for k in 0..pts.len() {
                let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
                let (ay, by) = (a.1 as f32 + 0.5, b.1 as f32 + 0.5);
                if (ay <= fy && by > fy) || (by <= fy && ay > fy) {
                    xs.push(a.0 as f32 + 0.5 + (fy - ay) / (by - ay) * (b.0 - a.0) as f32);
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    for x in (pair[0].ceil() as i32 - 1).max(0)..=(pair[1].floor() as i32).min(w as i32 - 1) {
                        let cx = x as f32 + 0.5;
                        if cx >= pair[0] && cx <= pair[1] {
                            m[y as usize * w + x as usize] = true;
                        }
                    }
                }
            }
        }
        // 지나간 길도 포함
        for k in 0..pts.len() {
            let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
            for (x, y) in ops::line(a.0, a.1, b.0, b.1) {
                if let Some(i) = self.doc.idx(x, y) {
                    m[i] = true;
                }
            }
        }
        m
    }

    // ---------- 화면 ----------
    fn ensure_texture(&mut self, ctx: &egui::Context) {
        let (w, h) = (self.doc.w, self.doc.h);
        let need_full = self.doc.changed || self.tex.as_ref().is_none_or(|t| t.resolution() != [w, h]);
        if need_full {
            let c = self.doc.composite();
            let img = egui::ColorImage::new([w, h], c.iter().map(|p| c32(*p)).collect());
            match &mut self.tex {
                Some(t) if t.resolution() == [w, h] => t.set(img, TextureOptions::NEAREST),
                _ => self.tex = Some(ctx.load_texture("canvas", img, TextureOptions::NEAREST)),
            }
            self.doc.changed = false;
            self.doc.region = None;
            self.used_dirty = true;
            self.pm.cache = None;
        } else if let Some([x0, y0, x1, y1]) = self.doc.region.take() {
            let c = self.doc.composite_rect(x0, y0, x1, y1);
            let img = egui::ColorImage::new([x1 - x0 + 1, y1 - y0 + 1], c.iter().map(|p| c32(*p)).collect());
            if let Some(t) = &mut self.tex {
                t.set_partial([x0, y0], img, TextureOptions::NEAREST);
            }
            self.used_dirty = true;
            self.pm.cache = None;
        }
        if self.checker.is_none() {
            let img = egui::ColorImage::new(
                [2, 2],
                vec![Color32::WHITE, Color32::from_gray(200), Color32::from_gray(200), Color32::WHITE],
            );
            let opt = TextureOptions {
                wrap_mode: egui::TextureWrapMode::Repeat,
                ..TextureOptions::NEAREST
            };
            self.checker = Some(ctx.load_texture("checker", img, opt));
        }
    }

    /// w×h 그림을 avail 에 다 보이게 맞춰요
    fn fit(&mut self, avail: Vec2, w: usize, h: usize) {
        let z = ((avail.x - 40.0) / w as f32).min((avail.y - 40.0) / h as f32) * self.ppp;
        self.zoom = snap_zoom(if z >= 1.0 { z.floor() } else { z } / self.ppp, self.ppp);
        self.pan = Vec2::ZERO;
    }

    fn zoom_to(&mut self, nz: f32, at: Pos2, center: Pos2) {
        let f = nz / self.zoom;
        // 커서 아래 칸이 그대로 있게: (at - (center+pan)) 이 f 배가 돼요
        let rel = at - (center + self.pan);
        self.pan += rel - rel * f;
        self.zoom = nz;
    }

    /// 두 손가락 확대처럼 잘게 오는 배율. 정수 픽셀이 될 만큼 모이면 바꿔요.
    fn zoom_at(&mut self, factor: f32, at: Pos2, center: Pos2) {
        self.zoom_rest = (self.zoom_rest * factor).clamp(0.25, 4.0);
        let nz = snap_zoom(self.zoom * self.zoom_rest, self.ppp);
        if nz != self.zoom {
            self.zoom_rest = (self.zoom * self.zoom_rest / nz).clamp(0.25, 4.0);
            self.zoom_to(nz, at, center);
        }
    }

    fn zoom_step(&mut self, up: bool, at: Pos2, center: Pos2) {
        self.zoom_rest = 1.0;
        self.zoom_to(step_zoom(self.zoom, self.ppp, up), at, center);
    }

    /// 화면 가운데를 두고 한 단계 확대·축소(단추·글쇠)
    fn zoom_mid(&mut self, up: bool) {
        self.zoom_step(up, Pos2::ZERO, Pos2::ZERO);
    }

    /// 실제 픽셀 경계에 맞춘 자리(칸 너비가 들쭉날쭉하지 않게)
    fn px_snap(&self, p: Pos2) -> Pos2 {
        Pos2::new((p.x * self.ppp).round() / self.ppp, (p.y * self.ppp).round() / self.ppp)
    }

    /// 상태 줄과 캔버스 위에 같이 보이는 안내
    fn notice(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.status = s.clone();
        self.notice = Some((s, std::time::Instant::now()));
    }

    fn notice_ui(&mut self, ctx: &egui::Context) {
        let Some((s, t)) = &self.notice else { return };
        let left = 3.0 - t.elapsed().as_secs_f32();
        if left <= 0.0 {
            self.notice = None;
            return;
        }
        egui::Area::new(egui::Id::unique("notice"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -56.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| ui.add(egui::Label::new(egui::RichText::new(s).strong()).extend()));
            });
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(left));
    }

    /// 켠 뒤 한 번: 창이 화면보다 크면 줄이고 최대화해요. 그다음부터는 크기를 기억해요.
    fn window_size(&mut self, ctx: &egui::Context) {
        let v = ctx.input(|i| i.viewport().clone());
        let Some(inner) = v.inner_rect.map(|r| r.size()) else { return };
        if !self.win_ready {
            let Some(mon) = v.monitor_size.filter(|m| m.x > 1.0 && m.y > 1.0) else { return };
            self.win_ready = true;
            // 제목 줄과 작업 표시줄 자리를 빼요
            let room = Vec2::new(mon.x - 16.0, mon.y - 90.0);
            let want = Vec2::from(self.prefs.win_size);
            let big = want.x > room.x || want.y > room.y;
            if big {
                let s = want.min(room * 0.92);
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(s));
                self.prefs.win_size = s.into();
            }
            if big || self.prefs.win_max {
                self.prefs.win_max = true;
                self.win_grow = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            }
            return;
        }
        if v.minimized == Some(true) || v.fullscreen == Some(true) {
            return;
        }
        if self.win_grow {
            // 최대화가 끝날 때까지는 크기를 기억하지 않아요
            self.win_grow = v.maximized != Some(true) && self.drag.is_none();
            self.fit_next |= v.maximized == Some(true);
            return;
        }
        self.prefs.win_max = v.maximized == Some(true);
        if !self.prefs.win_max && inner.x >= 200.0 && inner.y >= 200.0 {
            self.prefs.win_size = inner.into();
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        if self.fit_next {
            self.fit(avail.size(), self.doc.w, self.doc.h);
            self.fit_next = false;
        }
        self.ensure_texture(&ctx);
        let (w, h) = (self.doc.w as f32, self.doc.h as f32);
        let center = avail.center();
        // ----- 입력 -----
        let (pointer, mods, scroll, zdelta, space, press_at) = ctx.input(|i| {
            let mut wheel = Vec2::ZERO;
            let mut press_at = None;
            for e in &i.events {
                match e {
                    egui::Event::MouseWheel { delta, .. } => wheel += *delta,
                    egui::Event::PointerButton { pos, pressed: true, .. } if press_at.is_none() => press_at = Some(*pos),
                    _ => {}
                }
            }
            (
                i.pointer.clone(),
                i.modifiers,
                wheel,
                i.zoom_delta(),
                i.key_down(Key::Space),
                press_at,
            )
        });
        let hover_pos = pointer.hover_pos().filter(|p| avail.contains(*p));
        if let Some(p) = hover_pos {
            if resp.hovered() {
                if zdelta != 1.0 {
                    self.zoom_at(zdelta, p, center);
                } else if scroll.y != 0.0 && !mods.shift {
                    self.zoom_step(scroll.y > 0.0, p, center);
                } else if scroll != Vec2::ZERO {
                    self.pan += Vec2::new(scroll.y + scroll.x, 0.0);
                }
            }
        }

        let z = self.zoom;
        let origin = self.px_snap(center + self.pan - Vec2::new(w, h) * z / 2.0);
        let to_f = move |p: Pos2| -> [f64; 2] { [((p.x - origin.x) / z) as f64, ((p.y - origin.y) / z) as f64] };
        let to_cell = move |p: Pos2| -> (i32, i32) { (((p.x - origin.x) / z).floor() as i32, ((p.y - origin.y) / z).floor() as i32) };
        self.hover = hover_pos.filter(|_| resp.hovered() || self.drag.is_some()).map(to_cell);
        let pressed = |b| pointer.button_pressed(b);
        let press_pos = press_at.or(pointer.press_origin());
        let started_here = press_pos.is_some_and(|p| avail.contains(p)) && resp.hovered();
        if self.drag.is_none() && started_here && matches!(self.dialog, Dialog::None) {
            // 누른 자리 기준(한 화면 사이에 누르고 끌기까지 와도 시작점이 맞게)
            let at = press_pos.or(hover_pos).unwrap_or_default();
            let cell = to_cell(at);
            if pressed(PointerButton::Middle)
                || (space && pressed(PointerButton::Primary))
                || (self.tool == Tool::Hand && pressed(PointerButton::Primary))
            {
                self.drag = Some(Drag::Pan);
            } else if pressed(PointerButton::Primary) || pressed(PointerButton::Secondary) {
                let sec = pressed(PointerButton::Secondary);
                if self.fx.cmp.is_some() {
                    self.fx.cmp_drag = true;
                } else if let Some(m) = self.fx_blocks() {
                    self.notice(m);
                } else if self.adj.is_some() || self.dz.is_some() {
                    self.notice("열린 창을 닫으면 다시 그릴 수 있어요");
                } else if self.tool.is_vec() {
                    self.vec_press(to_f(at), sec, &mods);
                } else {
                    let cell = self.snap_cell(cell);
                    self.begin(cell, sec, &mods, at);
                }
            }
        }

        if self.fx.cmp_drag {
            if let (Some(c), Some(p)) = (&mut self.fx.cmp, pointer.latest_pos()) {
                c.x = ((p.x - origin.x) / (w * z)).clamp(0.0, 1.0);
            }
            if !pointer.any_down() {
                self.fx.cmp_drag = false;
            }
        }
        if let Some(p) = hover_pos.or(pointer.latest_pos()) {
            self.vec_move(to_f(p), pointer.any_down(), &mods);
        }
        if let Some(drag) = self.drag.take() {
            let down = pointer.any_down();
            let cell = hover_pos.or(pointer.latest_pos()).map(to_cell).unwrap_or((0, 0));
            let cell = self.snap_cell(cell);
            self.drag = self.continue_drag(drag, cell, down, &mods, pointer.delta(), pointer.latest_pos());
        }

        // ----- 그리기 -----
        let z = self.zoom;
        let size = Vec2::new(w, h) * z;
        let origin = self.px_snap(center + self.pan - size / 2.0);
        let crect = Rect::from_min_size(origin, size);
        let cell_rect = move |x: i32, y: i32| Rect::from_min_size(origin + Vec2::new(x as f32, y as f32) * z, Vec2::splat(z));
        let painter = ui.painter_at(avail);
        painter.rect_filled(avail, 0.0, Color32::from_gray(38));
        // 배경
        let (a, b) = self.bg.colors();
        if self.bg == Bg::Checker {
            if let Some(t) = &self.checker {
                // 체크 한 칸 = 화면에서 8px 이상, 캔버스 칸의 2의 거듭제곱
                let mut s = 1.0;
                while s * self.zoom < 8.0 {
                    s *= 2.0;
                }
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(w / s / 2.0, h / s / 2.0));
                painter.image(t.id(), crect, uv, Color32::WHITE);
                let _ = (a, b);
            }
        } else {
            painter.rect_filled(crect, 0.0, a);
        }
        self.ensure_ref(&ctx);
        if self.prefs.ref_under {
            self.draw_ref(&painter, crect);
        }
        if let Some(t) = &self.tex {
            painter.image(t.id(), crect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        painter.rect_stroke(crect, 0.0, Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Outside);
        if !self.prefs.ref_under {
            self.draw_ref(&painter, crect);
        }
        self.cmp_draw(&ctx, &painter, crect);

        // 보이는 칸 범위
        let vx0 = (((avail.left() - origin.x) / self.zoom).floor().max(0.0)) as i32;
        let vy0 = (((avail.top() - origin.y) / self.zoom).floor().max(0.0)) as i32;
        let vx1 = (((avail.right() - origin.x) / self.zoom).ceil().min(w)) as i32;
        let vy1 = (((avail.bottom() - origin.y) / self.zoom).ceil().min(h)) as i32;

        let step = self.prefs.grid_step as i32;
        if self.grid && self.zoom >= 6.0 {
            let g = Stroke::new(1.0, Color32::from_black_alpha(28));
            let g8 = Stroke::new(1.0, Color32::from_black_alpha(70));
            for x in vx0..=vx1 {
                let sx = origin.x + x as f32 * self.zoom;
                painter.line_segment(
                    [
                        Pos2::new(sx, crect.top().max(avail.top())),
                        Pos2::new(sx, crect.bottom().min(avail.bottom())),
                    ],
                    if step > 0 && x % step == 0 { g8 } else { g },
                );
            }
            for y in vy0..=vy1 {
                let sy = origin.y + y as f32 * self.zoom;
                painter.line_segment(
                    [
                        Pos2::new(crect.left().max(avail.left()), sy),
                        Pos2::new(crect.right().min(avail.right()), sy),
                    ],
                    if step > 0 && y % step == 0 { g8 } else { g },
                );
            }
        }

        // 도형 미리보기 / 올가미 길
        match &self.drag {
            Some(Drag::Shape { start, end, color }) => {
                let col = c32(*color);
                for (x, y) in self.shape_cells(*start, *end, mods.shift) {
                    if x >= 0 && y >= 0 && (x as f32) < w && (y as f32) < h {
                        painter.rect_filled(cell_rect(x, y), 0.0, col);
                    }
                }
            }
            Some(Drag::SelRect { start, end, .. }) => {
                let r = Rect::from_two_pos(
                    cell_rect(start.0.min(end.0), start.1.min(end.1)).min,
                    cell_rect(start.0.max(end.0), start.1.max(end.1)).max,
                );
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::WHITE), StrokeKind::Middle);
                painter.rect_stroke(r.expand(1.0), 0.0, Stroke::new(1.0, Color32::BLACK), StrokeKind::Middle);
            }
            Some(Drag::Lasso { pts, .. }) => {
                let line: Vec<Pos2> = pts.iter().map(|(x, y)| cell_rect(*x, *y).center()).collect();
                painter.add(egui::Shape::line(line, Stroke::new(1.5, Color32::from_rgb(255, 80, 160))));
            }
            _ => {}
        }

        self.draw_overlays(&painter, origin, [vx0, vy0, vx1, vy1], &mods);
        self.vec_overlay(&painter, origin);
        self.fx_overlay(&painter, origin, [vx0, vy0, vx1, vy1]);

        // 선택 영역 테두리(보이는 곳만)
        if let Some(s) = &self.doc.sel {
            let wi = self.doc.w as i32;
            let on =
                |x: i32, y: i32| x >= 0 && y >= 0 && x < wi && (y as usize) < self.doc.h && s.mask[y as usize * self.doc.w + x as usize];
            let (sx0, sy0) = ((s.x0 as i32).max(vx0), (s.y0 as i32).max(vy0));
            let (sx1, sy1) = ((s.x1 as i32).min(vx1 - 1), (s.y1 as i32).min(vy1 - 1));
            let dark = Stroke::new(3.0, Color32::from_black_alpha(200));
            let light = Stroke::new(1.0, Color32::WHITE);
            let mut segs = vec![];
            for y in sy0..=sy1 {
                for x in sx0..=sx1 {
                    if !on(x, y) {
                        continue;
                    }
                    let r = cell_rect(x, y);
                    if !on(x - 1, y) {
                        segs.push([r.left_top(), r.left_bottom()]);
                    }
                    if !on(x + 1, y) {
                        segs.push([r.right_top(), r.right_bottom()]);
                    }
                    if !on(x, y - 1) {
                        segs.push([r.left_top(), r.right_top()]);
                    }
                    if !on(x, y + 1) {
                        segs.push([r.left_bottom(), r.right_bottom()]);
                    }
                }
            }
            for s in &segs {
                painter.line_segment(*s, dark);
            }
            for s in &segs {
                painter.line_segment(*s, light);
            }
        }

        // 붓 자국 미리보기
        if let (Some((hx, hy)), None) = (self.hover, &self.drag) {
            if self.tool.is_brush() || self.tool.is_shape() {
                let col = match self.tool {
                    Tool::Eraser => Color32::from_rgba_unmultiplied(255, 255, 255, 60),
                    Tool::Shade => Color32::from_rgba_unmultiplied(0, 0, 0, 50),
                    _ => {
                        let p = self.primary;
                        Color32::from_rgba_unmultiplied(p[0], p[1], p[2], 150)
                    }
                };
                let cells = if let Some(a) = self.last_dot.filter(|_| mods.shift && self.tool.is_brush()) {
                    let mut seen = HashSet::new();
                    ops::line(a.0, a.1, hx, hy)
                        .into_iter()
                        .flat_map(|(x, y)| self.brush_cells(x, y))
                        .filter(|c| c.0 >= vx0 && c.1 >= vy0 && c.0 < vx1 && c.1 < vy1 && seen.insert(*c))
                        .collect()
                } else if self.tool.is_brush() || self.tool == Tool::Line {
                    self.brush_cells(hx, hy)
                } else {
                    self.mirrored(hx, hy)
                };
                for (x, y) in cells {
                    let r = cell_rect(x, y);
                    painter.rect_filled(r, 0.0, col);
                    if self.zoom >= 4.0 {
                        painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_white_alpha(120)), StrokeKind::Inside);
                    }
                }
            } else if self.zoom >= 3.0 && (hx as f32) < w && (hy as f32) < h && hx >= 0 && hy >= 0 {
                painter.rect_stroke(
                    cell_rect(hx, hy),
                    0.0,
                    Stroke::new(1.0, Color32::from_white_alpha(160)),
                    StrokeKind::Inside,
                );
            }
        }
        if self.mirror_x {
            let sx = origin.x + w / 2.0 * self.zoom;
            painter.line_segment(
                [Pos2::new(sx, crect.top()), Pos2::new(sx, crect.bottom())],
                Stroke::new(1.0, Color32::from_rgb(80, 160, 255)),
            );
        }
        if self.mirror_y {
            let sy = origin.y + h / 2.0 * self.zoom;
            painter.line_segment(
                [Pos2::new(crect.left(), sy), Pos2::new(crect.right(), sy)],
                Stroke::new(1.0, Color32::from_rgb(80, 160, 255)),
            );
        }

        let cursor = match (&self.drag, self.tool) {
            (Some(Drag::Pan), _) => egui::CursorIcon::Grabbing,
            (Some(Drag::Move { .. }), _) => egui::CursorIcon::Move,
            _ if space => egui::CursorIcon::Grab,
            (_, Tool::Hand) => egui::CursorIcon::Grab,
            _ => egui::CursorIcon::Crosshair,
        };
        if resp.hovered() {
            ctx.set_cursor_icon(cursor);
        }
    }

    fn begin(&mut self, cell: (i32, i32), sec: bool, mods: &egui::Modifiers, pos: Pos2) {
        let (x, y) = cell;
        // Alt + 클릭 = 스포이드(선택 도구는 빼기 방식이라 제외)
        if mods.alt && !self.tool.is_sel() {
            self.pick(x, y, sec);
            return;
        }
        if self.tool.edits_px() && self.doc.layer().is_vec() {
            self.notice("벡터 레이어예요. 벡터 도구(P·Y·A·O)로 고치거나, 레이어의 '픽셀로 굽기'로 보통 레이어로 바꾸세요");
            return;
        }
        if self.tool.edits_px() && !self.doc.active_visible() {
            self.notice(format!("'{}' 레이어가 숨겨져 있어요. 눈 단추로 켜면 그릴 수 있어요", self.doc.layer().name));
            return;
        }
        if self.tool == Tool::Eraser && self.doc.layer().alpha_lock {
            self.notice("'빈칸 잠금'을 켠 레이어라 지울 수 없어요. 레이어에서 잠금을 끄세요");
            return;
        }
        let col = if sec { self.secondary } else { self.primary };
        match self.tool {
            Tool::Hand => self.drag = Some(Drag::Pan),
            Tool::Pencil | Tool::Eraser | Tool::Shade => {
                self.doc.commit_floating();
                self.doc.begin_stroke(self.tool.name());
                let color = if self.tool == Tool::Pencil { Some(col) } else { None };
                let dir = if sec { 1 } else { -1 };
                let mut seen = HashSet::new();
                // Shift + 클릭 = 마지막으로 뗀 칸에서 여기까지 직선
                match self.last_dot.filter(|_| mods.shift) {
                    Some(a) => {
                        for (x, y) in ops::line(a.0, a.1, x, y) {
                            self.dab(x, y, color, dir, &mut seen);
                        }
                    }
                    None => self.dab(x, y, color, dir, &mut seen),
                }
                self.drag = Some(Drag::Paint {
                    last: cell,
                    color,
                    dir,
                    seen,
                });
            }
            Tool::Fill => self.fill(x, y, col),
            Tool::Line | Tool::Rect | Tool::Ellipse => {
                self.drag = Some(Drag::Shape {
                    start: cell,
                    end: cell,
                    color: col,
                })
            }
            Tool::Picker => self.pick(x, y, sec),
            Tool::Swap => self.swap_at(x, y),
            Tool::Reduce => {
                self.doc.commit_floating();
                let mut mask = vec![false; self.doc.w * self.doc.h];
                self.reduce_mark(&mut mask, cell);
                self.drag = Some(Drag::Reduce { mask, last: cell });
            }
            Tool::Smudge => self.smudge_begin(cell),
            Tool::Grad => {
                if self.doc.idx(x, y).is_some() {
                    self.doc.commit_floating();
                    self.drag = Some(Drag::Grad { a: cell, b: cell });
                }
            }
            Tool::VPen | Tool::VBrush | Tool::VSel | Tool::VShape => {}
            Tool::Select | Tool::Lasso | Tool::Wand => {
                let mode = Self::sel_mode(mods);
                let inside = self.doc.idx(x, y).is_some_and(|i| self.doc.sel.as_ref().is_some_and(|s| s.mask[i]));
                if inside && mode == SelMode::New && !sec {
                    if self.doc.lift() {
                        self.drag = Some(Drag::Move { last: cell });
                    }
                    return;
                }
                self.doc.commit_floating();
                match self.tool {
                    Tool::Select => {
                        self.drag = Some(Drag::SelRect {
                            start: cell,
                            end: cell,
                            start_pos: pos,
                            mode,
                        })
                    }
                    Tool::Lasso => self.drag = Some(Drag::Lasso { pts: vec![cell], mode }),
                    _ => {
                        let Some(i) = self.doc.idx(x, y) else {
                            if mode == SelMode::New {
                                self.doc.deselect();
                            }
                            return;
                        };
                        let (w, h) = (self.doc.w, self.doc.h);
                        if mode == SelMode::New && self.doc.layer().px[i][3] == 0 && !self.wand_contig {
                            self.doc.deselect();
                            return;
                        }
                        let line = if self.wand_contig && self.prefs.wand_line {
                            crate::edit::wand_line_mask(&self.doc.layer().px, w, h, i % w, i / w, self.prefs.wand_ltol)
                        } else {
                            None
                        };
                        let m = line.unwrap_or_else(|| ops::region(&self.doc.layer().px, w, h, i % w, i / w, self.wand_tol, self.wand_contig));
                        self.apply_sel(m, mode);
                    }
                }
            }
        }
    }

    fn continue_drag(
        &mut self,
        drag: Drag,
        cell: (i32, i32),
        down: bool,
        mods: &egui::Modifiers,
        delta: Vec2,
        pos: Option<Pos2>,
    ) -> Option<Drag> {
        match drag {
            Drag::Pan => {
                self.pan += delta;
                down.then_some(Drag::Pan)
            }
            Drag::Paint {
                last,
                color,
                dir,
                mut seen,
            } => {
                if cell != last {
                    for (x, y) in ops::line(last.0, last.1, cell.0, cell.1).into_iter().skip(1) {
                        self.dab(x, y, color, dir, &mut seen);
                    }
                }
                if !down {
                    self.doc.end_stroke();
                    self.last_dot = Some(cell);
                }
                down.then_some(Drag::Paint {
                    last: cell,
                    color,
                    dir,
                    seen,
                })
            }
            Drag::Shape { start, color, .. } => {
                if down {
                    return Some(Drag::Shape { start, end: cell, color });
                }
                self.doc.commit_floating();
                self.doc.begin_stroke(self.tool.name());
                for (x, y) in self.shape_cells(start, cell, mods.shift) {
                    if self.tool == Tool::Line || self.pattern.hit(x, y) {
                        self.doc.put(x, y, color);
                    }
                }
                self.doc.end_stroke();
                None
            }
            Drag::SelRect {
                start, start_pos, mode, ..
            } => {
                if down {
                    return Some(Drag::SelRect {
                        start,
                        end: cell,
                        start_pos,
                        mode,
                    });
                }
                let tap = pos.is_some_and(|p| p.distance(start_pos) < 6.0);
                if tap {
                    if mode == SelMode::New {
                        self.doc.deselect();
                    }
                    return None;
                }
                let (w, h) = (self.doc.w as i32, self.doc.h as i32);
                let x0 = start.0.min(cell.0).clamp(0, w - 1) as usize;
                let x1 = start.0.max(cell.0).clamp(0, w - 1) as usize;
                let y0 = start.1.min(cell.1).clamp(0, h - 1) as usize;
                let y1 = start.1.max(cell.1).clamp(0, h - 1) as usize;
                if let Some(s) = Selection::rect(self.doc.w, self.doc.h, x0, y0, x1, y1) {
                    self.apply_sel(s.mask, mode);
                }
                None
            }
            Drag::Lasso { mut pts, mode } => {
                if pts.last() != Some(&cell) {
                    pts.push(cell);
                }
                if down {
                    return Some(Drag::Lasso { pts, mode });
                }
                if pts.len() < 3 {
                    if mode == SelMode::New {
                        self.doc.deselect();
                    }
                    return None;
                }
                let m = self.lasso_mask(&pts);
                self.apply_sel(m, mode);
                None
            }
            Drag::Reduce { mut mask, last } => {
                if cell != last {
                    for p in ops::line(last.0, last.1, cell.0, cell.1).into_iter().skip(1) {
                        self.reduce_mark(&mut mask, p);
                    }
                }
                if down {
                    return Some(Drag::Reduce { mask, last: cell });
                }
                self.reduce_apply(&mask);
                None
            }
            Drag::Smudge { mut st, last } => {
                if cell != last {
                    for p in ops::line(last.0, last.1, cell.0, cell.1).into_iter().skip(1) {
                        self.smudge_step(&mut st, p, false);
                    }
                }
                down.then_some(Drag::Smudge { st, last: cell })
            }
            Drag::Grad { a, .. } => {
                if down {
                    return Some(Drag::Grad { a, b: cell });
                }
                self.grad_apply(a, cell);
                None
            }
            Drag::Move { last } => {
                if cell != last {
                    self.doc.move_floating(cell.0 - last.0, cell.1 - last.1);
                }
                down.then_some(Drag::Move { last: cell })
            }
        }
    }

    // ---------- 단축키 ----------
    /// 어느 화면에서나 같은 파일 단축키(Ctrl 을 누른 채). 처리했으면 true
    fn file_key(&mut self, key: Key, mods: &egui::Modifiers) -> bool {
        match key {
            Key::S => {
                self.save(mods.shift);
            }
            Key::O => self.file_open(),
            Key::N => {
                self.dialog = Dialog::New {
                    w: self.doc.w,
                    h: self.doc.h,
                }
            }
            Key::E if mods.shift => self.quick_save(),
            Key::E => self.dialog = Dialog::Export { scale: 1 },
            _ => return false,
        }
        true
    }

    fn clear_sel(&mut self, label: &str) {
        if self.doc.floating.is_none() && self.doc.sel.is_some() && self.doc.layer().alpha_lock {
            self.notice("'빈칸 잠금'을 켠 레이어라 지울 수 없어요. 레이어에서 잠금을 끄세요");
            return;
        }
        self.doc.clear_sel_area(label);
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if self.adj.is_some() || self.dz.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.close_tool_windows();
            }
            return;
        }
        self.vec_keys(ctx);
        let mut copy = false;
        let mut cut = false;
        let mut paste = false;
        let (_mods, keys) = ctx.input(|i| {
            for e in &i.events {
                match e {
                    egui::Event::Copy => copy = true,
                    egui::Event::Cut => cut = true,
                    egui::Event::Paste(_) => paste = true,
                    _ => {}
                }
            }
            let keys: Vec<(Key, egui::Modifiers)> = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
                    _ => None,
                })
                .collect();
            (i.modifiers, keys)
        });
        if copy || cut {
            if let Some(f) = self.doc.copy_sel() {
                self.clip = Some(f);
                if cut {
                    self.clear_sel("잘라내기");
                }
                self.status = if cut { "잘라냈어요" } else { "복사했어요" }.into();
            }
        }
        if paste {
            self.paste();
        }
        for (key, mods) in keys {
            if mods.command {
                match key {
                    Key::Z if mods.shift => {
                        self.doc.redo();
                    }
                    Key::Z => {
                        self.doc.undo();
                    }
                    Key::Y => {
                        self.doc.redo();
                    }
                    Key::A => self.doc.select_all(),
                    Key::D => self.doc.deselect(),
                    Key::I if mods.shift => self.doc.invert_sel(),
                    Key::C => {
                        if let Some(f) = self.doc.copy_sel() {
                            self.clip = Some(f);
                            self.status = "복사했어요".into();
                        }
                    }
                    Key::X => {
                        if let Some(f) = self.doc.copy_sel() {
                            self.clip = Some(f);
                            self.clear_sel("잘라내기");
                        }
                    }
                    Key::V => self.paste(),
                    _ => {
                        self.file_key(key, &mods);
                    }
                }
                continue;
            }
            if let Some(t) = Tool::ALL.into_iter().find(|t| self.tool_key(*t) == key) {
                self.tool = t;
                self.back_tool = None;
                continue;
            }
            match key {
                Key::X => std::mem::swap(&mut self.primary, &mut self.secondary),
                Key::Delete | Key::Backspace => self.clear_sel("지우기"),
                Key::Escape if self.fx.cmp.is_some() => self.cmp_end(),
                Key::Escape => self.doc.deselect(),
                Key::Enter => self.doc.commit_floating(),
                Key::OpenBracket => self.brush = (self.brush - 1).max(1),
                Key::CloseBracket => self.brush = (self.brush + 1).min(32),
                Key::Plus | Key::Equals => self.zoom_mid(true),
                Key::Minus => self.zoom_mid(false),
                Key::Num0 => self.fit_next = true,
                Key::Num3 if mods.shift => self.grid = !self.grid,
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
                    if (self.doc.sel.is_some() || self.doc.floating.is_some()) =>
                {
                    let s = if mods.shift { 8 } else { 1 };
                    let (dx, dy) = match key {
                        Key::ArrowLeft => (-s, 0),
                        Key::ArrowRight => (s, 0),
                        Key::ArrowUp => (0, -s),
                        _ => (0, s),
                    };
                    self.doc.lift();
                    self.doc.move_floating(dx, dy);
                }
                _ => {}
            }
        }
    }

    fn paste(&mut self) {
        if let Some(mut f) = self.clip.clone() {
            // 화면 가운데 근처가 아니라 원래 자리에 붙여요(이어서 옮기기 쉬움)
            f.x = f.x.clamp(0, (self.doc.w as i32 - 1).max(0));
            f.y = f.y.clamp(0, (self.doc.h as i32 - 1).max(0));
            self.doc.paste(f);
            if !self.tool.is_sel() {
                self.tool = Tool::Select;
            }
            self.status = "붙여넣었어요. 끌어서 옮기고 Enter로 내려놓아요.".into();
        }
    }

    // ---------- 패널 ----------
    fn menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("파일", |ui| {
                if ui.button("새 캔버스…  Ctrl+N").clicked() {
                    self.dialog = Dialog::New {
                        w: self.doc.w,
                        h: self.doc.h,
                    };
                }
                if ui.button("열기…  Ctrl+O").clicked() {
                    self.file_open();
                }
                self.recent_menu(ui);
                if ui.button("이미지를 새 레이어로 가져오기…").clicked() {
                    self.import_layer();
                }
                if ui.button("PNG 빠른 저장  Ctrl+Shift+E").on_hover_text("작업 폴더에 1배 투명 PNG로 바로 저장해요(이름_크기_색수_v번호.png)").clicked() {
                    self.quick_save();
                }
                ui.separator();
                if ui.button("저장  Ctrl+S").clicked() {
                    self.save(false);
                }
                if ui.button("다른 이름으로 저장…  Ctrl+Shift+S").clicked() {
                    self.save(true);
                }
                if ui.button("PNG로 내보내기…  Ctrl+E").clicked() {
                    self.dialog = Dialog::Export { scale: 1 };
                }
                ui.separator();
                if ui.button("끝내기").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("편집", |ui| {
                if ui.add_enabled(self.mode_can_undo(false), egui::Button::new("되돌리기  Ctrl+Z")).clicked() {
                    self.mode_undo(false);
                }
                if ui.add_enabled(self.mode_can_undo(true), egui::Button::new("다시 실행  Ctrl+Y")).clicked() {
                    self.mode_undo(true);
                }
                ui.separator();
                // 복사·붙여넣기도 지금 화면의 선택에 써요
                let draw = self.an.mode == anim_ui::Mode::Draw;
                let anim = self.an.mode == anim_ui::Mode::Anim;
                let has = (draw && (self.doc.sel.is_some() || self.doc.floating.is_some())) || (anim && self.ap.sel.is_some());
                if ui.add_enabled(has, egui::Button::new("복사  Ctrl+C")).clicked() {
                    if anim {
                        self.ap_copy(false);
                    } else {
                        self.clip = self.doc.copy_sel();
                    }
                }
                if ui.add_enabled(has, egui::Button::new("잘라내기  Ctrl+X")).clicked() {
                    if anim {
                        self.ap_copy(true);
                    } else {
                        self.clip = self.doc.copy_sel();
                        self.clear_sel("잘라내기");
                    }
                }
                if ui.add_enabled(self.clip.is_some() && (draw || anim), egui::Button::new("붙여넣기  Ctrl+V")).clicked() {
                    if anim {
                        self.ap_paste(false);
                    } else {
                        self.paste();
                    }
                }
            });
            ui.menu_button("선택", |ui| {
                if ui.button("전체 선택  Ctrl+A").clicked() {
                    self.doc.select_all();
                }
                if ui.button("선택 풀기  Esc").clicked() {
                    self.doc.deselect();
                }
                if ui.button("선택 반전  Ctrl+Shift+I").clicked() {
                    self.doc.invert_sel();
                }
                ui.separator();
                if ui.button("지우기  Delete").clicked() {
                    self.clear_sel("지우기");
                }
                if ui.button("주색으로 채우기").clicked() {
                    self.doc.fill_sel(self.primary);
                }
                if ui.button("외곽선 두르기").on_hover_text("고른 곳의 그림 둘레 빈 칸을 주색으로 칠해요").clicked() {
                    let n = self.doc.outline_sel(self.primary);
                    self.status = if n > 0 { "주색으로 외곽선을 둘렀어요".into() } else { "두를 자리가 없어요".into() };
                }
                if ui.button("내려놓기  Enter").clicked() {
                    self.doc.commit_floating();
                }
                ui.separator();
                self.sel_menu_items(ui);
                ui.separator();
                self.protect_menu(ui);
            });
            ui.menu_button("그림", |ui| {
                if ui.button("좌우 뒤집기").clicked() {
                    self.doc.flip(true);
                }
                if ui.button("상하 뒤집기").clicked() {
                    self.doc.flip(false);
                }
                ui.separator();
                if ui.button("캔버스 크기…").clicked() {
                    self.dialog = Dialog::Resize {
                        w: self.doc.w,
                        h: self.doc.h,
                        ax: 1,
                        ay: 1,
                    };
                }
                ui.separator();
                if ui.button("색 조정…").clicked() {
                    self.open_adjust();
                }
                if ui.button("도트 크기 자유롭게…").clicked() {
                    self.open_dz(None);
                }
                ui.separator();
                if ui.button("그림 크기(배율)…").clicked() {
                    self.dialog = Dialog::Scale {
                        w: self.doc.w,
                        h: self.doc.h,
                        keep: true,
                    };
                }
            });
            ui.menu_button("보기", |ui| {
                ui.checkbox(&mut self.grid, "격자  Shift+3");
                if ui.button(if self.fx.cmp.is_some() { "좌우 비교 끝내기" } else { "좌우 비교 (원본·적용 직전·버전)" }).clicked() {
                    if self.fx.cmp.is_some() {
                        self.cmp_end();
                    } else {
                        self.cmp_start(None);
                    }
                }
                if ui.button("고립 점 검사…").clicked() {
                    self.open_iso();
                }
                ui.horizontal(|ui| {
                    ui.label("배경");
                    for b in [Bg::Checker, Bg::White, Bg::Night, Bg::Green] {
                        ui.selectable_value(&mut self.bg, b, b.name());
                    }
                });
                if ui.button("화면에 맞추기  0").clicked() {
                    self.fit_next = true;
                }
                if ui.button("100%").clicked() {
                    self.zoom = 1.0 / self.ppp;
                    self.pan = Vec2::ZERO;
                }
                ui.separator();
                if ui.button("보기 설정(격자·안내선·참고 이미지)…").clicked() {
                    self.dialog = Dialog::View {
                        o_vert: true,
                        p: self.doc.w / 2,
                    };
                }
                if ui.button("단축키…").clicked() {
                    self.dialog = Dialog::Keys { wait: None };
                }
            });
            self.link_button(ui);
        });
    }

    fn options_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            icons::show(ui, self.tool.icon());
            ui.strong(self.tool.name());
            ui.separator();
            if self.tool.is_brush() || self.tool == Tool::Line {
                ui.label("붓 크기");
                for s in [1, 2, 3, 5, 9] {
                    ui.selectable_value(&mut self.brush, s, s.to_string());
                }
                ui.add(egui::DragValue::new(&mut self.brush).range(1..=32));
                ui.checkbox(&mut self.round, "둥글게");
            }
            if matches!(self.tool, Tool::Pencil | Tool::Eraser | Tool::Fill | Tool::Rect | Tool::Ellipse) {
                egui::ComboBox::from_id_salt("pattern")
                    .selected_text(self.pattern.name())
                    .show_ui(ui, |ui| {
                        for p in Pattern::ALL {
                            ui.selectable_value(&mut self.pattern, p, p.name());
                        }
                    });
            }
            if self.tool.is_brush() || self.tool.is_shape() {
                ui.checkbox(&mut self.mirror_x, "좌우 대칭");
                ui.checkbox(&mut self.mirror_y, "상하 대칭");
            }
            match self.tool {
                Tool::Rect | Tool::Ellipse => {
                    ui.checkbox(&mut self.shape_fill, "속 채우기 (Shift = 반대로)");
                }
                Tool::Line => {
                    self.iso_opt(ui);
                    ui.weak("Shift = 가로·세로·45°");
                }
                Tool::Fill => {
                    ui.checkbox(&mut self.fill_contig, "이어진 곳만");
                    ui.add(egui::Slider::new(&mut self.fill_tol, 0..=128).text("허용 오차"));
                }
                Tool::Wand => {
                    ui.checkbox(&mut self.wand_contig, "이어진 곳만");
                    if ui
                        .checkbox(&mut self.prefs.wand_line, "선은 선 전체")
                        .on_hover_text("가는 선을 누르면 대각선·비슷한 색까지 이어진 선 전체를 골라요")
                        .changed()
                    {
                        self.prefs.save();
                    }
                    if self.prefs.wand_line && ui.add(egui::Slider::new(&mut self.prefs.wand_ltol, 0..=60).text("비슷한 색")).changed() {
                        self.prefs.save();
                    }
                    ui.add(egui::Slider::new(&mut self.wand_tol, 0..=128).text("허용 오차"));
                }
                Tool::Shade => {
                    ui.weak("왼쪽 = 어둡게, 오른쪽 = 밝게 (OKLab, 한 번 끄는 동안 칸마다 한 단계)");
                }
                Tool::Picker => {
                    ui.weak("왼쪽 = 주색, 오른쪽 = 보조색. 다른 도구에서는 Alt+클릭");
                }
                Tool::Hand => {
                    ui.weak("끌어서 화면 옮기기. 다른 도구에서는 Space+끌기 또는 가운데 버튼");
                }
                Tool::Swap | Tool::Reduce | Tool::Smudge | Tool::Grad => self.tool_opts(ui),
                Tool::VPen | Tool::VBrush | Tool::VSel | Tool::VShape => self.vec_opts(ui),
                _ => {}
            }
            if self.tool.is_sel() {
                ui.weak("Shift = 더하기, Alt = 빼기. 안쪽을 끌면 옮기기, 화살표 1칸(Shift 8칸)");
                if ui.button("풀기").clicked() {
                    self.doc.deselect();
                }
                if self.doc.sel.is_some() || self.doc.floating.is_some() {
                    if ui.button("좌우 뒤집기").clicked() {
                        self.doc.flip(true);
                    }
                    if ui.button("상하 뒤집기").clicked() {
                        self.doc.flip(false);
                    }
                    if ui.button("지우기").clicked() {
                        self.clear_sel("지우기");
                    }
                    if ui.button("주색으로 채우기").clicked() {
                        self.doc.fill_sel(self.primary);
                    }
                }
                if self.doc.floating.is_some() && ui.button("내려놓기").clicked() {
                    self.doc.commit_floating();
                }
            }
        });
    }

    fn toolbox(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        // 두 줄로(벡터 도구까지 다 보이게)
        for row in Tool::ALL.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for &t in row {
                    let key = format!("{:?}", self.tool_key(t));
                    if icons::tool_button(ui, t.icon(), t.name(), self.tool == t).on_hover_text(format!("{} ({key})", t.name())).clicked() {
                        self.tool = t;
                        self.back_tool = None;
                    }
                }
            });
        }
        ui.add_space(8.0);
        ui.separator();
        self.color_box(ui);
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("실제 크기");
            for s in [1, 2, 4] {
                ui.selectable_value(&mut self.preview_scale, s, format!("{s}×"));
            }
        });
        let Some(t) = &self.tex else { return };
        let mut size = Vec2::new(self.doc.w as f32, self.doc.h as f32) * self.preview_scale as f32 / ui.ctx().pixels_per_point();
        let maxw = ui.available_width();
        if size.x > maxw {
            size *= maxw / size.x;
        }
        if size.y > 240.0 {
            size *= 240.0 / size.y;
        }
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        let (a, _) = self.bg.colors();
        ui.painter()
            .rect_filled(r, 0.0, if self.bg == Bg::Checker { Color32::from_gray(230) } else { a });
        ui.painter()
            .image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }

    fn history_panel(&mut self, ui: &mut egui::Ui) {
        let n = self.doc.undo.len();
        let labels: Vec<String> = self.doc.undo.iter().map(|s| s.label.clone()).collect();
        let redo: Vec<String> = self.doc.redo.iter().rev().map(|s| s.label.clone()).collect();
        egui::ScrollArea::vertical().id_salt("hist").max_height(160.0).show(ui, |ui| {
            let mut target: Option<isize> = None;
            if ui.selectable_label(n == 0, "처음 상태").clicked() {
                target = Some(0);
            }
            for (i, l) in labels.iter().enumerate() {
                if ui.selectable_label(i + 1 == n, l).clicked() {
                    target = Some(i as isize + 1);
                }
            }
            for (i, l) in redo.iter().enumerate() {
                if ui.add(egui::Button::new(egui::RichText::new(l).weak()).frame(false)).clicked() {
                    target = Some((n + i + 1) as isize);
                }
            }
            if let Some(t) = target {
                let t = t as usize;
                while self.doc.undo.len() > t && self.doc.undo() {}
                while self.doc.undo.len() < t && self.doc.redo() {}
            }
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let (mut esc, enter) = dialog_keys(ctx);
        match &mut dialog {
            Dialog::None => {}
            Dialog::New { w, h } => {
                egui::Window::new("새 캔버스")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            for s in [16, 32, 48, 64, 128, 256] {
                                if ui.button(format!("{s}×{s}")).clicked() {
                                    *w = s;
                                    *h = s;
                                }
                            }
                        });
                        size_fields(ui, w, h);
                        ui.horizontal(|ui| {
                            if ui.button("만들기").clicked() || enter {
                                if !self.ok_to_leave() {
                                    return;
                                }
                                self.replace_doc(Document::new(*w, *h), None);
                                self.status = format!("새 {}×{} 캔버스", w, h);
                                close = true;
                            }
                            if ui.button("취소").clicked() {
                                close = true;
                            }
                        });
                    });
            }
            Dialog::Resize { w, h, ax, ay } => {
                egui::Window::new("캔버스 크기")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.label(format!(
                            "지금 {}×{}. 그림은 그대로 두고 둘레를 늘리거나 잘라요.",
                            self.doc.w, self.doc.h
                        ));
                        size_fields(ui, w, h);
                        ui.label("기준 위치");
                        egui::Grid::new("anchor").spacing(Vec2::splat(2.0)).show(ui, |ui| {
                            for yy in 0..3 {
                                for xx in 0..3 {
                                    if ui
                                        .selectable_label(*ax == xx && *ay == yy, if *ax == xx && *ay == yy { "●" } else { "○" })
                                        .clicked()
                                    {
                                        *ax = xx;
                                        *ay = yy;
                                    }
                                }
                                ui.end_row();
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("바꾸기").clicked() || enter {
                                self.doc.resize_canvas(*w, *h, *ax, *ay);
                                self.fit_next = true;
                                close = true;
                            }
                            if ui.button("취소").clicked() {
                                close = true;
                            }
                        });
                    });
            }
            Dialog::Scale { w, h, keep } => {
                egui::Window::new("그림 크기")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.label("가까운 칸으로 키우거나 줄여요(새 색은 안 생겨요).");
                        ui.horizontal(|ui| {
                            for (lbl, f) in [("½", 0.5), ("2×", 2.0), ("3×", 3.0), ("4×", 4.0)] {
                                if ui.button(lbl).clicked() {
                                    *w = ((self.doc.w as f32 * f) as usize).max(1);
                                    *h = ((self.doc.h as f32 * f) as usize).max(1);
                                }
                            }
                        });
                        let (ow, oh) = (*w, *h);
                        size_fields(ui, w, h);
                        ui.checkbox(keep, "비율 유지");
                        if *keep {
                            if *w != ow {
                                *h = (*w * self.doc.h / self.doc.w).max(1);
                            } else if *h != oh {
                                *w = (*h * self.doc.w / self.doc.h).max(1);
                            }
                        }
                        ui.horizontal(|ui| {
                            if ui.button("바꾸기").clicked() || enter {
                                self.doc.scale_image(*w, *h);
                                self.fit_next = true;
                                close = true;
                            }
                            if ui.button("취소").clicked() {
                                close = true;
                            }
                        });
                    });
            }
            Dialog::Export { scale } => {
                egui::Window::new("내보내기")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("배율");
                            for s in [1, 2, 4, 8, 16] {
                                ui.selectable_value(scale, s, format!("{s}×"));
                            }
                        });
                        ui.label(format!("{}×{} 픽셀", self.doc.w * *scale, self.doc.h * *scale));
                        ui.horizontal(|ui| {
                            if ui.button("저장할 곳 고르기…").clicked() || enter {
                                self.export_png(*scale);
                                close = true;
                            }
                            if ui.button("취소").clicked() {
                                close = true;
                            }
                        });
                        ui.weak("게임에는 원래 크기(1×) PNG를 써요. 크게 키운 PNG는 보여 주기용이에요.");
                        ui.separator();
                        ui.label("도트 JSON (팔레트 + 칸마다 색 번호)");
                        ui.horizontal(|ui| {
                            if ui.button("JSON 저장…").clicked() {
                                self.export_json(false, false, ctx);
                            }
                            if ui.button("JSON 복사").clicked() {
                                self.export_json(false, true, ctx);
                            }
                        });
                        ui.label("골격 JSON (부위 지도, 눈·입 위치, 그리는 순서, 동작 표)");
                        ui.horizontal(|ui| {
                            if ui.button("골격 JSON 저장…").clicked() {
                                self.export_json(true, false, ctx);
                            }
                            if ui.button("복사").clicked() {
                                self.export_json(true, true, ctx);
                            }
                        });
                    });
            }
            Dialog::Import(imp) => {
                if self.import_window(ctx, imp) {
                    close = true;
                }
            }
            Dialog::Quit => {
                egui::Modal::new(egui::Id::unique("quit")).show(ctx, |ui| {
                    ui.heading("저장하지 않은 그림이 있어요");
                    ui.label("끝내기 전에 저장할까요?");
                    ui.horizontal(|ui| {
                        if (ui.button("저장하고 끝내기").clicked() || enter) && self.save(false) {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            close = true;
                        }
                        if ui.button("저장 안 하고 끝내기").clicked() {
                            self.allow_close = true;
                            self.autosave_clear();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            close = true;
                        }
                        if ui.button("취소").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::View { o_vert, p } => close = self.view_dialog(ctx, o_vert, p),
            Dialog::Keys { wait } => {
                // 키를 기다리는 중의 Esc 는 기다리기만 그만둬요
                esc &= wait.is_none();
                close = self.keys_dialog(ctx, wait)
            }
        }
        close |= esc;
        self.adjust_window(ctx);
        self.dz_window(ctx);
        self.tidy_window(ctx);
        self.iso_window(ctx);
        if !close && matches!(self.dialog, Dialog::None) {
            self.dialog = dialog;
        }
    }

    /// 지금 그림을 닫아도 되는지. 저장 안 한 것이 있으면 저장할지 물어요.
    fn ok_to_leave(&mut self) -> bool {
        if !self.doc.dirty {
            return true;
        }
        let r = rfd::MessageDialog::new()
            .set_title("도트 공방")
            .set_description("저장하지 않은 그림이 있어요. 저장하고 계속할까요?\n'아니요'를 누르면 지금 그림을 버려요.")
            .set_buttons(rfd::MessageButtons::YesNoCancel)
            .show();
        match r {
            rfd::MessageDialogResult::Yes => self.save(false),
            rfd::MessageDialogResult::No => true,
            _ => false,
        }
    }
}

fn size_fields(ui: &mut egui::Ui, w: &mut usize, h: &mut usize) {
    ui.horizontal(|ui| {
        ui.label("가로");
        ui.add(egui::DragValue::new(w).range(1..=MAX_W));
        ui.label("세로");
        ui.add(egui::DragValue::new(h).range(1..=MAX_H));
        ui.weak(format!("(최대 {MAX_W}×{MAX_H})"));
    });
}

impl eframe::App for DotApp {
    /// 창이 최소화돼 있어도 불려요
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.link_tick(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ppp = ctx.pixels_per_point();
        if ppp != self.ppp {
            // 배율이 다른 화면으로 옮기면 실제 픽셀 크기를 지켜요
            self.zoom = snap_zoom(self.zoom * self.ppp / ppp, ppp);
            self.ppp = ppp;
        }
        self.window_size(&ctx);

        // 창 닫기: 저장 안 한 변경이 있으면 물어봐요
        if ctx.input(|i| i.viewport().close_requested()) && self.doc.dirty && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Dialog::Quit;
        }
        // 끌어다 놓은 파일 열기
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if let Some(p) = dropped.first() {
            self.open_path(p);
        }

        if matches!(self.dialog, Dialog::None) && !ctx.egui_wants_keyboard_input() && self.drag.is_none() {
            // 1·2·3 = 그리기·골격·애니메이션 (웹과 같아요)
            let m = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } if modifiers.is_none() => match key {
                        Key::Num1 => Some(anim_ui::Mode::Draw),
                        Key::Num2 => Some(anim_ui::Mode::Rig),
                        Key::Num3 => Some(anim_ui::Mode::Anim),
                        _ => None,
                    },
                    _ => None,
                })
            });
            if let Some(m) = m {
                if m != self.an.mode {
                    self.set_mode(m);
                }
            }
        }
        if matches!(self.dialog, Dialog::None) {
            if self.an.mode == anim_ui::Mode::Draw {
                self.shortcuts(&ctx);
            } else if self.an.mode == anim_ui::Mode::Space {
                self.space_keys(&ctx);
            } else {
                self.anim_shortcuts(&ctx);
            }
        }
        self.anim_tick(&ctx);
        self.vec_tick();
        self.space_tick(&ctx);
        self.autosave_tick();
        if self.doc.outline_dirty && self.drag.is_none() {
            self.doc.refresh_outline();
        }

        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("새 그림")
            .to_string();
        let title = format!("{}{} — 도트 공방", if self.doc.dirty { "• " } else { "" }, name);
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }

        egui::Panel::top("menu").show(ui, |ui| {
            self.menu(ui);
            self.mode_bar(ui);
            if self.an.mode == anim_ui::Mode::Anim {
                self.ap_opts(ui);
            }
            if self.an.mode == anim_ui::Mode::Draw {
                if self.fx.cmp.is_some() {
                    self.cmp_bar(ui);
                } else {
                    self.options_bar(ui);
                }
            }
        });
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{}×{}", self.doc.w, self.doc.h));
                ui.separator();
                // 작업 공간은 배율과 자리를 위쪽 막대에서 따로 봐요
                if self.an.mode != anim_ui::Mode::Space {
                    let at = if self.an.mode == anim_ui::Mode::Anim { self.ap.hover } else { self.hover };
                    match at {
                        Some((x, y)) if x >= 0 && y >= 0 && (x as usize) < self.doc.w && (y as usize) < self.doc.h => {
                            ui.label(format!("칸 {x}, {y}"))
                        }
                        _ => ui.label("칸 –"),
                    };
                    if let Some(s) = &self.doc.sel {
                        ui.separator();
                        ui.label(format!("선택 {}×{}", s.x1 - s.x0 + 1, s.y1 - s.y0 + 1));
                    }
                    ui.separator();
                    if ui.small_button("−").clicked() {
                        self.zoom_mid(false);
                    }
                    ui.label(format!("{:.0}%", self.zoom * self.ppp * 100.0));
                    if ui.small_button("+").clicked() {
                        self.zoom_mid(true);
                    }
                    if ui.small_button("맞춤").clicked() {
                        self.fit_next = true;
                    }
                    ui.checkbox(&mut self.grid, "격자");
                    ui.separator();
                }
                ui.label(&self.status);
            });
        });
        if self.an.mode == anim_ui::Mode::Draw {
            egui::Panel::left("tools").resizable(false).exact_size(94.0).show(ui, |ui| {
                ui.vertical_centered(|ui| self.toolbox(ui));
            });
        }
        if self.an.mode == anim_ui::Mode::Anim {
            egui::Panel::left("atools").resizable(false).exact_size(94.0).show(ui, |ui| {
                ui.vertical_centered(|ui| self.ap_toolbox(ui));
            });
        }
        egui::Panel::right("dock").resizable(true).default_size(280.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.an.mode == anim_ui::Mode::Space {
                    self.space_panel(ui);
                    egui::CollapsingHeader::new("색")
                        .default_open(false)
                        .show(ui, |ui| self.color_panel(ui));
                    return;
                }
                if self.an.mode != anim_ui::Mode::Draw {
                    if self.an.mode == anim_ui::Mode::Rig {
                        egui::CollapsingHeader::new("골격(부위 나누기)")
                            .default_open(true)
                            .show(ui, |ui| self.rig_panel(ui));
                    } else {
                        self.anim_panel(ui);
                    }
                    egui::CollapsingHeader::new("색")
                        .default_open(false)
                        .show(ui, |ui| self.color_panel(ui));
                    return;
                }
                self.preview(ui);
                ui.separator();
                let has_src = self.doc.source.is_some();
                egui::CollapsingHeader::new("이미지 변환")
                    .default_open(has_src)
                    .open(std::mem::take(&mut self.open_conv).then_some(true))
                    .show(ui, |ui| self.convert_panel(ui));
                egui::CollapsingHeader::new("색")
                    .default_open(true)
                    .show(ui, |ui| self.color_panel(ui));
                self.pm.open = false;
                egui::CollapsingHeader::new("팔레트 합치기")
                    .default_open(false)
                    .show(ui, |ui| self.pal_merge_panel(ui));
                egui::CollapsingHeader::new("레이어")
                    .default_open(true)
                    .show(ui, |ui| self.layer_panel(ui));
                egui::CollapsingHeader::new("버전")
                    .default_open(false)
                    .show(ui, |ui| self.versions_panel(ui));
                egui::CollapsingHeader::new("기록")
                    .default_open(false)
                    .show(ui, |ui| self.history_panel(ui));
            });
        });
        if self.an.mode == anim_ui::Mode::Anim {
            egui::Panel::bottom("timeline").resizable(false).show(ui, |ui| self.timeline_ui(ui));
        }
        egui::CentralPanel::no_frame().show(ui, |ui| {
            if self.an.mode == anim_ui::Mode::Draw {
                self.canvas(ui)
            } else if self.an.mode == anim_ui::Mode::Space {
                self.space_canvas(ui)
            } else {
                self.anim_canvas(ui)
            }
        });

        self.color_window(&ctx);
        self.link_window(&ctx);
        self.dialogs(&ctx);
        self.notice_ui(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // 창 크기를 기억해요
        self.prefs.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_is_whole_screen_pixels() {
        for ppp in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let mut z = 0.3 / ppp;
            for up in [true, false] {
                for _ in 0..40 {
                    let n = step_zoom(z, ppp, up);
                    let p = n * ppp;
                    assert!(p < 1.0 || (p - p.round()).abs() < 1e-3, "{ppp} {p}");
                    // 끝에 닿기 전에는 늘 움직여요
                    assert!(n != z || p <= ZOOM_MIN * 1.01 || p >= ZOOM_MAX * ppp - 1.0, "{ppp} {p}");
                    z = n;
                }
            }
        }
    }
    #[test]
    fn names_with_dots_keep_their_tail() {
        assert_eq!(with_ext("a v1.2".into(), "dotpj"), PathBuf::from("a v1.2.dotpj"));
        assert_eq!(with_ext("a.DOTPJ".into(), "dotpj"), PathBuf::from("a.DOTPJ"));
    }
}
