//! 작업 공간(웹 space.js): 넓은 바닥에 보드를 놓고, 슬라이스로 내보내고, 타일로 레벨을 그려요.
//! 데이터는 doc.space (작업 파일에 같이 저장). 되돌리기는 작업 공간만의 기록을 따로 써요.

use super::*;
use crate::anim::{Anim, Prep};
use crate::space::{self, Board, Img, Kind, MapCell, MapLayer, Slice, Space, Tile, TileSrc};
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(super) enum STool {
    #[default]
    Move,
    Hand,
    Slice,
    Tile,
    Draw,
    Erase,
    Pick,
}

#[derive(Clone, PartialEq)]
enum SSel {
    Board(String),
    Slice(String, String),
}

enum SDrag {
    Pan { sx: f32, sy: f32, cx: f64, cy: f64 },
    MBoard { id: String, ox: i64, oy: i64, wx: f64, wy: f64, pushed: bool },
    MSlice { id: String, ox: i64, oy: i64, wx: f64, wy: f64, pushed: bool },
    Rect { board: String, ax: i64, ay: i64, bx: i64, by: i64 },
    Paint { last: Option<(i64, i64)>, erase: bool, pushed: bool },
}

type Snap = (Vec<Board>, Vec<Slice>, Vec<Tile>);

pub(super) struct SpaceState {
    tool: STool,
    drag: Option<SDrag>,
    sel: Option<SSel>,
    tile: Option<String>,
    rot: u32,
    flip: bool,
    scale: u32,
    t: f64,
    playing: bool,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    gen: u64,
    tex: HashMap<String, (TextureHandle, (u64, i64))>,
    thumbs: HashMap<String, (TextureHandle, (u64, i64))>,
    cur: Option<Img>,
    works: HashMap<String, Option<Img>>,
    acache: RefCell<HashMap<(String, usize), Img>>,
    tab: u8,
    pix_w: usize,
    pix_h: usize,
    map_w: usize,
    map_h: usize,
    map_g: usize,
    tile_g: usize,
    tile_n: usize,
    tile_d: u32,
    add_anim: usize,
    hover: Option<(String, i64, i64)>,
    rect: Rect,
}

impl Default for SpaceState {
    fn default() -> Self {
        Self {
            tool: STool::Move,
            drag: None,
            sel: None,
            tile: None,
            rot: 0,
            flip: false,
            scale: 1,
            t: 0.0,
            playing: false,
            undo: vec![],
            redo: vec![],
            gen: 0,
            tex: HashMap::new(),
            thumbs: HashMap::new(),
            cur: None,
            works: HashMap::new(),
            acache: RefCell::new(HashMap::new()),
            tab: 0,
            pix_w: 32,
            pix_h: 32,
            map_w: 20,
            map_h: 12,
            map_g: 16,
            tile_g: 16,
            tile_n: 1,
            tile_d: 150,
            add_anim: 0,
            hover: None,
            rect: Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0)),
        }
    }
}

/// 보드 그림을 앱에서 가져와요
struct AppSrc<'a> {
    anims: &'a [Anim],
    prep: Option<&'a Prep>,
    cur: Option<&'a Img>,
    cur_size: (usize, usize),
    works: &'a HashMap<String, Option<Img>>,
    acache: &'a RefCell<HashMap<(String, usize), Img>>,
}

fn frame_at(durs: &[f64], t: f64) -> usize {
    let total: f64 = durs.iter().sum();
    if total <= 0.0 {
        return 0;
    }
    let mut r = t.rem_euclid(total);
    for (i, d) in durs.iter().enumerate() {
        if r < *d {
            return i;
        }
        r -= d;
    }
    0
}

impl space::Source for AppSrc<'_> {
    fn cur(&self) -> Option<Img> {
        self.cur.cloned()
    }
    fn cur_size(&self) -> (usize, usize) {
        self.cur_size
    }
    fn anim(&self, id: &str, t: f64) -> Option<Img> {
        let r = self.prep?;
        let a = self.anims.iter().find(|a| a.id == id)?;
        if a.frames.is_empty() {
            return None;
        }
        let durs: Vec<f64> = a.frames.iter().map(|f| f.d.max(1) as f64).collect();
        let i = frame_at(&durs, t);
        let key = (id.to_string(), i);
        if let Some(v) = self.acache.borrow().get(&key) {
            return Some(v.clone());
        }
        let c = crate::anim::composite(r, a, &a.frames[i], true);
        let img = Img { w: c.vw, h: c.vh, px: c.px };
        self.acache.borrow_mut().insert(key, img.clone());
        Some(img)
    }
    fn anim_size(&self) -> (usize, usize) {
        let (w, h) = self.cur_size;
        let m = 6 * crate::anim::sc(w, h).max(1) as usize;
        (w + 2 * m, h + 2 * m)
    }
    fn anim_frames(&self, id: &str) -> Vec<(f64, f64)> {
        let Some(a) = self.anims.iter().find(|a| a.id == id) else { return vec![] };
        let mut t = 0.0;
        a.frames
            .iter()
            .map(|f| {
                let d = f.d.max(1) as f64;
                let r = (t, d);
                t += d;
                r
            })
            .collect()
    }
    fn work(&self, path: &str) -> Option<Img> {
        self.works.get(path).cloned().flatten()
    }
}

macro_rules! src {
    ($s:expr) => {
        AppSrc {
            anims: &$s.doc.anims,
            prep: $s.an.prep.as_ref(),
            cur: $s.ss.cur.as_ref(),
            cur_size: ($s.doc.w, $s.doc.h),
            works: &$s.ss.works,
            acache: &$s.ss.acache,
        }
    };
}

/// 장 목록에서 시간 t 가 들어간 장의 시작 시각
fn tkey(fr: &[(f64, f64)], t: f64) -> i64 {
    if fr.len() <= 1 {
        return 0;
    }
    let durs: Vec<f64> = fr.iter().map(|f| f.1).collect();
    fr[frame_at(&durs, t)].0 as i64
}

fn img_tex(ctx: &egui::Context, name: &str, i: &Img, checker: bool) -> TextureHandle {
    let mut bytes = Vec::with_capacity(i.w * i.h * 4);
    for y in 0..i.h {
        for x in 0..i.w {
            let p = i.px[y * i.w + x];
            if !checker {
                bytes.extend_from_slice(&p);
                continue;
            }
            let bg: [u8; 3] = if ((x / 4) + (y / 4)) % 2 == 0 { [255, 255, 255] } else { [0xe8, 0xe2, 0xea] };
            let a = p[3] as u32;
            for k in 0..3 {
                bytes.push(((p[k] as u32 * a + bg[k] as u32 * (255 - a) + 127) / 255) as u8);
            }
            bytes.push(255);
        }
    }
    let img = egui::ColorImage::from_rgba_unmultiplied([i.w.max(1), i.h.max(1)], &bytes);
    ctx.load_texture(name, img, TextureOptions::NEAREST)
}

impl DotApp {
    // ---------- 준비·기록 ----------

    /// 작업 공간에 들어올 때: 지금 그림을 다시 읽고, 보드가 없으면 하나 놓아요
    pub(super) fn space_enter(&mut self) {
        if self.doc.outline_dirty {
            self.doc.refresh_outline();
        }
        self.ss.cur = Some(Img { w: self.doc.w, h: self.doc.h, px: self.doc.composite() });
        self.ss.acache.borrow_mut().clear();
        self.ss.drag = None;
        self.ss_load_works();
        self.ss.gen += 1;
        if self.doc.space.boards.is_empty() {
            let name = self.work_name();
            self.ss_place(Board { id: crate::vector::new_id("b"), name, x: 0, y: 0, kind: Kind::Cur });
        }
    }

    fn work_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("그림")
            .to_string()
    }

    fn ss_load_works(&mut self) {
        let paths: Vec<String> = self
            .doc
            .space
            .boards
            .iter()
            .filter_map(|b| if let Kind::Work { path } = &b.kind { Some(path.clone()) } else { None })
            .collect();
        for p in paths {
            if self.ss.works.contains_key(&p) {
                continue;
            }
            let img = Document::load_project(std::path::Path::new(&p))
                .ok()
                .map(|(d, _)| Img { w: d.w, h: d.h, px: d.composite() });
            self.ss.works.insert(p, img);
        }
    }

    fn ss_snap(&self) -> Snap {
        let s = &self.doc.space;
        (s.boards.clone(), s.slices.clone(), s.tiles.clone())
    }

    fn ss_push(&mut self) {
        let s = self.ss_snap();
        self.ss.undo.push(s);
        if self.ss.undo.len() > 40 {
            self.ss.undo.remove(0);
        }
        self.ss.redo.clear();
        self.ss_changed();
    }

    /// 한 번의 붓질에 기록은 한 번만
    fn ss_push_once(&mut self) {
        let need = match &mut self.ss.drag {
            Some(SDrag::Paint { pushed, .. }) => !std::mem::replace(pushed, true),
            _ => true,
        };
        if need {
            self.ss_push();
        }
    }

    fn ss_changed(&mut self) {
        self.ss.gen += 1;
        self.doc.dirty = true;
    }

    pub(super) fn space_undo(&mut self, redo: bool) {
        let cur = self.ss_snap();
        let (a, b) = if redo { (&mut self.ss.redo, &mut self.ss.undo) } else { (&mut self.ss.undo, &mut self.ss.redo) };
        let Some((bo, sl, ti)) = a.pop() else { return };
        b.push(cur);
        self.doc.space.boards = bo;
        self.doc.space.slices = sl;
        self.doc.space.tiles = ti;
        self.ss.sel = None;
        self.ss_load_works();
        self.ss_changed();
        self.status = if redo { "다시 했어요".into() } else { "되돌렸어요".into() };
    }

    fn ss_size(&self, b: &Board) -> (usize, usize) {
        space::board_size(b, &src!(self))
    }

    fn ss_moving(&self, b: &Board) -> bool {
        space::board_frames(&self.doc.space, &src!(self), b, 0).len() > 1
    }

    /// 새 보드는 다른 보드 오른쪽 빈 자리에
    fn ss_place(&mut self, mut b: Board) {
        let (mut x, mut y) = (0i64, 0i64);
        for o in &self.doc.space.boards {
            let (ow, _) = self.ss_size(o);
            x = x.max(o.x + ow as i64 + 24);
            y = y.min(o.y);
        }
        if self.doc.space.boards.is_empty() {
            (x, y) = (0, 0);
        }
        b.x = x;
        b.y = y;
        self.ss_push();
        let id = b.id.clone();
        self.doc.space.boards.push(b);
        self.ss_load_works();
        self.ss.sel = Some(SSel::Board(id.clone()));
        self.ss_focus(&id);
    }

    fn ss_focus_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let r = self.ss.rect;
        let z = ((r.width() as f64 - 80.0) / w.max(1.0)).min((r.height() as f64 - 80.0) / h.max(1.0)).clamp(0.5, 32.0);
        let c = &mut self.doc.space.cam;
        c.z = z;
        c.x = x + w / 2.0 - r.width() as f64 / 2.0 / z;
        c.y = y + h / 2.0 - r.height() as f64 / 2.0 / z;
    }

    fn ss_focus(&mut self, id: &str) {
        let Some(b) = self.doc.space.board(id).cloned() else { return };
        let (w, h) = self.ss_size(&b);
        self.ss_focus_rect(b.x as f64, b.y as f64, w as f64, h as f64);
    }

    fn ss_fit_all(&mut self) {
        if self.doc.space.boards.is_empty() {
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
        for b in &self.doc.space.boards {
            let (w, h) = self.ss_size(b);
            x0 = x0.min(b.x);
            y0 = y0.min(b.y);
            x1 = x1.max(b.x + w as i64);
            y1 = y1.max(b.y + h as i64);
        }
        self.ss_focus_rect(x0 as f64, y0 as f64, (x1 - x0) as f64, (y1 - y0) as f64);
    }

    fn ss_delete_sel(&mut self) {
        let Some(sel) = self.ss.sel.clone() else { return };
        self.ss_push();
        let sp = &mut self.doc.space;
        match sel {
            SSel::Slice(id, _) => sp.slices.retain(|s| s.id != id),
            SSel::Board(id) => {
                sp.boards.retain(|b| b.id != id);
                sp.slices.retain(|s| s.board != id);
            }
        }
        self.ss.sel = None;
    }

    // ---------- 위 줄 ----------

    pub(super) fn space_bar(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        for (t, i, n, k) in [
            (STool::Move, Icon::Move, "옮기기", "V"),
            (STool::Hand, Icon::Hand, "손", "H"),
            (STool::Slice, Icon::Slice, "슬라이스", "K"),
            (STool::Tile, Icon::Tile, "타일 만들기", "T"),
            (STool::Draw, Icon::Pencil, "그리기", "B"),
            (STool::Erase, Icon::Eraser, "지우개", "E"),
            (STool::Pick, Icon::Picker, "스포이드", "I"),
        ] {
            ui.selectable_value(&mut self.ss.tool, t, (ic(i), n)).on_hover_text(k);
        }
        ui.separator();
        if ui.button(if self.ss.playing { (ic(Icon::Pause), "멈춤") } else { (ic(Icon::Play), "재생") }).clicked() {
            self.ss.playing = !self.ss.playing;
        }
        if ui.button("전체 보기").clicked() {
            self.ss_fit_all();
        }
        if ui.add_enabled(!self.ss.undo.is_empty(), egui::Button::new(ic(Icon::Undo))).on_hover_text("되돌리기 Ctrl+Z").clicked() {
            self.space_undo(false);
        }
        if ui.add_enabled(!self.ss.redo.is_empty(), egui::Button::new(ic(Icon::Redo))).on_hover_text("다시 하기 Ctrl+Y").clicked() {
            self.space_undo(true);
        }
        ui.label(format!("{:.0}%", self.doc.space.cam.z * 100.0));
    }

    pub(super) fn space_tick(&mut self, ctx: &egui::Context) {
        if self.an.mode != anim_ui::Mode::Space || !self.ss.playing {
            return;
        }
        self.ss.t += (ctx.input(|i| i.stable_dt).min(0.1) * 1000.0) as f64;
        ctx.request_repaint();
    }

    pub(super) fn space_keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let keys: Vec<(Key, egui::Modifiers)> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
                    _ => None,
                })
                .collect()
        });
        for (key, m) in keys {
            if m.command {
                match key {
                    Key::Z => self.space_undo(m.shift),
                    Key::Y => self.space_undo(true),
                    Key::S => {
                        self.save(m.shift);
                    }
                    _ => {}
                }
                continue;
            }
            let t = match key {
                Key::V => Some(STool::Move),
                Key::H => Some(STool::Hand),
                Key::K => Some(STool::Slice),
                Key::T => Some(STool::Tile),
                Key::B => Some(STool::Draw),
                Key::E => Some(STool::Erase),
                Key::I => Some(STool::Pick),
                _ => None,
            };
            if let Some(t) = t {
                self.ss.tool = t;
                continue;
            }
            match key {
                Key::R => self.ss.rot = (self.ss.rot + 90) % 360,
                Key::F => self.ss.flip = !self.ss.flip,
                Key::Delete | Key::Backspace => self.ss_delete_sel(),
                Key::Escape => self.set_mode(anim_ui::Mode::Draw),
                _ => {}
            }
        }
    }

    // ---------- 캔버스 ----------

    pub(super) fn space_canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let avail = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        self.ss.rect = avail;
        let (pointer, mods, scroll, zdelta, space_key, press_at) = ctx.input(|i| {
            let mut wheel = Vec2::ZERO;
            let mut press_at = None;
            for e in &i.events {
                match e {
                    egui::Event::MouseWheel { delta, .. } => wheel += *delta,
                    egui::Event::PointerButton { pos, pressed: true, .. } if press_at.is_none() => press_at = Some(*pos),
                    _ => {}
                }
            }
            (i.pointer.clone(), i.modifiers, wheel, i.zoom_delta(), i.key_down(Key::Space), press_at)
        });
        let hover_pos = pointer.hover_pos().filter(|p| avail.contains(*p));
        // 확대·축소(포인터 자리 고정)
        if let (Some(p), true) = (hover_pos, resp.hovered()) {
            let f = if zdelta != 1.0 {
                zdelta as f64
            } else if scroll.y > 0.0 {
                1.25
            } else if scroll.y < 0.0 {
                0.8
            } else {
                1.0
            };
            if f != 1.0 {
                let c = &mut self.doc.space.cam;
                let (sx, sy) = ((p.x - avail.min.x) as f64, (p.y - avail.min.y) as f64);
                let (wx, wy) = (c.x + sx / c.z, c.y + sy / c.z);
                c.z = (c.z * f).clamp(0.25, 48.0);
                c.x = wx - sx / c.z;
                c.y = wy - sy / c.z;
            }
        }
        let cam = self.doc.space.cam.clone();
        let z = cam.z;
        let o = avail.min;
        let w2s = move |x: f64, y: f64| Pos2::new(o.x + ((x - cam.x) * z) as f32, o.y + ((y - cam.y) * z) as f32);
        let s2w = move |p: Pos2| ((p.x - o.x) as f64 / z + cam.x, (p.y - o.y) as f64 / z + cam.y);
        let sizes: Vec<(usize, usize)> = self.doc.space.boards.iter().map(|b| self.ss_size(b)).collect();
        let hit_board = |p: Pos2, sp: &Space| -> Option<(usize, i64, i64)> {
            let (x, y) = s2w(p);
            for (i, b) in sp.boards.iter().enumerate().rev() {
                let (w, h) = sizes[i];
                if x >= b.x as f64 && y >= b.y as f64 && x < (b.x + w as i64) as f64 && y < (b.y + h as i64) as f64 {
                    return Some((i, (x - b.x as f64).floor() as i64, (y - b.y as f64).floor() as i64));
                }
            }
            None
        };
        let hit_slice = |p: Pos2, sp: &Space| -> Option<(String, String)> {
            let (x, y) = s2w(p);
            for s in sp.slices.iter().rev() {
                let Some(b) = sp.board(&s.board) else { continue };
                let (lx, ly) = (x - (b.x + s.x) as f64, y - (b.y + s.y) as f64);
                let (sw, sh) = (s.w as f64, s.h as f64);
                let near = |v: f64, m: f64| v >= -4.0 / z && v <= m + 4.0 / z;
                let edge = lx < 3.0 / z || ly < 3.0 / z || lx > sw - 3.0 / z || ly > sh - 3.0 / z;
                let tag = ly > sh && ly < sh + 15.0 / z;
                if (near(lx, sw) && near(ly, sh) && edge) || (tag && lx >= 0.0 && lx <= sw.max(40.0 / z)) {
                    return Some((s.id.clone(), s.board.clone()));
                }
            }
            None
        };

        // 마우스 올린 레벨 칸
        self.ss.hover = hover_pos.and_then(|p| hit_board(p, &self.doc.space)).and_then(|(i, x, y)| {
            let b = &self.doc.space.boards[i];
            if let Kind::Map { grid, .. } = &b.kind {
                Some((b.id.clone(), x.div_euclid(*grid as i64), y.div_euclid(*grid as i64)))
            } else {
                None
            }
        });

        // ----- 누르기 -----
        let press_pos = press_at.or(pointer.press_origin());
        let started_here = press_pos.is_some_and(|p| avail.contains(p)) && resp.hovered();
        let pressed = |b| pointer.button_pressed(b);
        if self.ss.drag.is_none() && started_here && (pressed(PointerButton::Primary) || pressed(PointerButton::Secondary) || pressed(PointerButton::Middle)) {
            let at = press_pos.or(hover_pos).unwrap_or_default();
            let pan = SDrag::Pan { sx: at.x, sy: at.y, cx: cam.x, cy: cam.y };
            let hb = hit_board(at, &self.doc.space);
            let (wx, wy) = s2w(at);
            if pressed(PointerButton::Middle) || space_key || self.ss.tool == STool::Hand {
                self.ss.drag = Some(pan);
            } else if self.ss.tool == STool::Move {
                if let Some((sid, bid)) = hit_slice(at, &self.doc.space) {
                    let s = self.doc.space.slices.iter().find(|s| s.id == sid).unwrap();
                    self.ss.drag = Some(SDrag::MSlice { id: sid.clone(), ox: s.x, oy: s.y, wx, wy, pushed: false });
                    self.ss.sel = Some(SSel::Slice(sid, bid));
                } else if let Some((i, _, _)) = hb {
                    let b = &self.doc.space.boards[i];
                    self.ss.sel = Some(SSel::Board(b.id.clone()));
                    self.ss.drag = Some(SDrag::MBoard { id: b.id.clone(), ox: b.x, oy: b.y, wx, wy, pushed: false });
                } else {
                    self.ss.sel = None;
                    self.ss.drag = Some(pan);
                }
            } else if let Some((i, x, y)) = hb {
                let id = self.doc.space.boards[i].id.clone();
                self.ss.sel = Some(SSel::Board(id.clone()));
                match self.ss.tool {
                    STool::Slice | STool::Tile => {
                        self.ss.drag = Some(SDrag::Rect { board: id, ax: x, ay: y, bx: x, by: y });
                    }
                    _ => {
                        let erase = self.ss.tool == STool::Erase || pressed(PointerButton::Secondary);
                        self.ss.drag = Some(SDrag::Paint { last: None, erase, pushed: false });
                        self.ss_paint(i, x, y, erase, true);
                    }
                }
            } else {
                self.ss.drag = Some(pan);
            }
        }

        // ----- 끌기 -----
        if let (Some(p), true) = (pointer.latest_pos(), pointer.any_down()) {
            let (x, y) = s2w(p);
            let mut push = false;
            match &mut self.ss.drag {
                Some(SDrag::Pan { sx, sy, cx, cy }) => {
                    self.doc.space.cam.x = *cx - (p.x - *sx) as f64 / z;
                    self.doc.space.cam.y = *cy - (p.y - *sy) as f64 / z;
                }
                Some(SDrag::MBoard { id, ox, oy, wx, wy, pushed }) => {
                    let (nx, ny) = ((*ox as f64 + x - *wx).round() as i64, (*oy as f64 + y - *wy).round() as i64);
                    if let Some(b) = self.doc.space.boards.iter().find(|b| b.id == *id) {
                        if (nx, ny) != (b.x, b.y) {
                            if !*pushed {
                                *pushed = true;
                                push = true;
                            }
                            let id = id.clone();
                            if push {
                                self.ss_push();
                            }
                            let b = self.doc.space.boards.iter_mut().find(|b| b.id == id).unwrap();
                            b.x = nx;
                            b.y = ny;
                            self.doc.dirty = true;
                        }
                    }
                }
                Some(SDrag::MSlice { id, ox, oy, wx, wy, pushed }) => {
                    let id = id.clone();
                    let (ox, oy, wx0, wy0) = (*ox, *oy, *wx, *wy);
                    let first = !*pushed;
                    let s = self.doc.space.slices.iter().find(|s| s.id == id).cloned();
                    let bs = s.as_ref().and_then(|s| self.doc.space.board(&s.board)).map(|b| self.ss_size(b));
                    if let (Some(s), Some((bw, bh))) = (s, bs) {
                        let nx = ((ox as f64 + x - wx0).round() as i64).clamp(0, (bw as i64 - s.w as i64).max(0));
                        let ny = ((oy as f64 + y - wy0).round() as i64).clamp(0, (bh as i64 - s.h as i64).max(0));
                        if (nx, ny) != (s.x, s.y) {
                            if first {
                                if let Some(SDrag::MSlice { pushed, .. }) = &mut self.ss.drag {
                                    *pushed = true;
                                }
                                self.ss_push();
                            }
                            let s = self.doc.space.slices.iter_mut().find(|s| s.id == id).unwrap();
                            s.x = nx;
                            s.y = ny;
                            self.doc.dirty = true;
                        }
                    }
                }
                Some(SDrag::Rect { board, ax, ay, bx, by }) => {
                    if let Some((i, b)) = self.doc.space.boards.iter().enumerate().find(|(_, b)| b.id == *board) {
                        let (w, h) = sizes[i];
                        let mut nx = ((x - b.x as f64).floor() as i64).clamp(0, w as i64 - 1);
                        let mut ny = ((y - b.y as f64).floor() as i64).clamp(0, h as i64 - 1);
                        if self.ss.tool == STool::Tile && mods.shift && !matches!(b.kind, Kind::Map { .. }) {
                            let g = self.ss.tile_g.max(1) as i64;
                            nx = *ax + ((nx - *ax + 1) as f64 / g as f64).ceil() as i64 * g - 1;
                            ny = *ay + ((ny - *ay + 1) as f64 / g as f64).ceil() as i64 * g - 1;
                        }
                        *bx = nx;
                        *by = ny;
                    }
                }
                Some(SDrag::Paint { erase, .. }) => {
                    let erase = *erase;
                    if let Some((i, bx, by)) = hit_board(p, &self.doc.space) {
                        self.ss_paint(i, bx, by, erase, false);
                    }
                }
                None => {}
            }
        }
        // ----- 놓기 -----
        if self.ss.drag.is_some() && !pointer.any_down() {
            if let Some(SDrag::Rect { board, ax, ay, bx, by }) = self.ss.drag.take() {
                let r = (ax.min(bx), ay.min(by), (bx - ax).unsigned_abs() as usize + 1, (by - ay).unsigned_abs() as usize + 1);
                self.ss_rect_done(&board, r);
            }
            self.ss.drag = None;
        }

        // ----- 그리기 -----
        let painter = ui.painter_at(avail);
        painter.rect_filled(avail, 0.0, Color32::from_rgb(0x2a, 0x26, 0x30));
        let g = 16.0 * z as f32;
        if g >= 12.0 {
            let o0 = w2s(0.0, 0.0);
            let st = Stroke::new(1.0, Color32::from_white_alpha(13));
            let mut x = avail.min.x + (o0.x - avail.min.x).rem_euclid(g);
            while x < avail.max.x {
                painter.line_segment([Pos2::new(x, avail.min.y), Pos2::new(x, avail.max.y)], st);
                x += g;
            }
            let mut y = avail.min.y + (o0.y - avail.min.y).rem_euclid(g);
            while y < avail.max.y {
                painter.line_segment([Pos2::new(avail.min.x, y), Pos2::new(avail.max.x, y)], st);
                y += g;
            }
        }
        let t = self.ss.t;
        let gen = self.ss.gen;
        let sel_board = match &self.ss.sel {
            Some(SSel::Board(b)) => Some(b.clone()),
            _ => None,
        };
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let mut any_moving = false;
        for (i, b) in self.doc.space.boards.iter().enumerate() {
            let (w, h) = sizes[i];
            let p0 = w2s(b.x as f64, b.y as f64);
            let r = Rect::from_min_size(p0, Vec2::new(w as f32 * z as f32, h as f32 * z as f32));
            if !r.expand(24.0).intersects(avail) {
                continue;
            }
            let src = src!(self);
            let fr = space::board_frames(&self.doc.space, &src, b, 0);
            any_moving |= fr.len() > 1;
            let key = (gen, tkey(&fr, t));
            let tex = match self.ss.tex.get(&b.id) {
                Some((th, k)) if *k == key => Some(th.clone()),
                _ => space::board_px(&self.doc.space, &src, b, t, 0).map(|img| {
                    let th = img_tex(&ctx, &format!("ws-{}", b.id), &img, true);
                    self.ss.tex.insert(b.id.clone(), (th.clone(), key));
                    th
                }),
            };
            match tex {
                Some(th) => {
                    painter.image(th.id(), r, uv, Color32::WHITE);
                }
                None => {
                    painter.rect_filled(r, 0.0, Color32::WHITE);
                    painter.text(
                        r.min + Vec2::new(6.0, 8.0),
                        egui::Align2::LEFT_TOP,
                        "그림을 읽지 못했어요",
                        egui::FontId::proportional(12.0),
                        Color32::from_rgb(0x8a, 0x80, 0x90),
                    );
                }
            }
            if let Kind::Map { grid, w: mw, h: mh, .. } = &b.kind {
                if z * *grid as f64 >= 8.0 {
                    let st = Stroke::new(1.0, Color32::from_black_alpha(30));
                    let mut gx = *grid;
                    while gx < *mw {
                        let x = p0.x + gx as f32 * z as f32;
                        painter.line_segment([Pos2::new(x, r.min.y), Pos2::new(x, r.max.y)], st);
                        gx += grid;
                    }
                    let mut gy = *grid;
                    while gy < *mh {
                        let y = p0.y + gy as f32 * z as f32;
                        painter.line_segment([Pos2::new(r.min.x, y), Pos2::new(r.max.x, y)], st);
                        gy += grid;
                    }
                }
            }
            let on = sel_board.as_deref() == Some(b.id.as_str());
            let col = if on { Color32::from_rgb(0xff, 0x5f, 0x8f) } else { Color32::from_white_alpha(90) };
            painter.rect_stroke(r.expand(0.5), 0.0, Stroke::new(if on { 2.0 } else { 1.0 }, col), StrokeKind::Outside);
            let clip = Rect::from_min_size(r.min - Vec2::new(2.0, 22.0), Vec2::new(r.width().max(40.0) + 4.0, 20.0));
            painter.with_clip_rect(clip).text(
                Pos2::new(r.min.x, r.min.y - 6.0),
                egui::Align2::LEFT_BOTTOM,
                format!("{}  {}×{}", b.name, w, h),
                egui::FontId::proportional(12.0),
                if on { Color32::from_rgb(0xff, 0x9f, 0xbd) } else { Color32::from_rgb(0xcf, 0xc6, 0xd6) },
            );
        }
        // 슬라이스
        for s in &self.doc.space.slices {
            let Some(b) = self.doc.space.board(&s.board) else { continue };
            let p0 = w2s((b.x + s.x) as f64, (b.y + s.y) as f64);
            let r = Rect::from_min_size(p0, Vec2::new(s.w as f32 * z as f32, s.h as f32 * z as f32));
            let on = matches!(&self.ss.sel, Some(SSel::Slice(id, _)) if *id == s.id);
            let col = if on { Color32::from_rgb(0xff, 0xd4, 0x00) } else { Color32::from_rgb(0x4f, 0xd1, 0xff) };
            let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            painter.extend(egui::Shape::dashed_line(&pts, Stroke::new(if on { 2.0 } else { 1.2 }, col), 5.0, 3.0));
            let font = egui::FontId::proportional(11.0);
            let gal = painter.layout_no_wrap(s.name.clone(), font, Color32::from_rgb(0x1b, 0x0f, 0x17));
            let tr = Rect::from_min_size(r.left_bottom(), Vec2::new(gal.size().x + 8.0, 15.0));
            painter.rect_filled(tr, 0.0, col);
            painter.galley(tr.min + Vec2::new(4.0, 1.0), gal, Color32::BLACK);
        }
        // 끌고 있는 네모
        if let Some(SDrag::Rect { board, ax, ay, bx, by }) = &self.ss.drag {
            if let Some(b) = self.doc.space.board(board) {
                let p0 = w2s((b.x + ax.min(bx)) as f64, (b.y + ay.min(by)) as f64);
                let (rw, rh) = ((bx - ax).abs() + 1, (by - ay).abs() + 1);
                let r = Rect::from_min_size(p0, Vec2::new(rw as f32 * z as f32, rh as f32 * z as f32));
                let col = if self.ss.tool == STool::Tile { Color32::from_rgb(0x7c, 0xff, 0x8a) } else { Color32::from_rgb(0xff, 0xd4, 0x00) };
                painter.rect_stroke(r, 0.0, Stroke::new(2.0, col), StrokeKind::Middle);
                painter.text(r.right_bottom() + Vec2::new(4.0, 4.0), egui::Align2::LEFT_TOP, format!("{rw}×{rh}"), egui::FontId::proportional(11.0), col);
            }
        }
        // 레벨에 놓을 타일 미리보기
        if let (Some((bid, gx, gy)), STool::Draw, Some(tid)) = (self.ss.hover.clone(), self.ss.tool, self.ss.tile.clone()) {
            let src = src!(self);
            if let (Some(b), Some(tl)) = (self.doc.space.board(&bid), self.doc.space.tile(&tid)) {
                if let (Kind::Map { grid, .. }, Some(p0)) = (&b.kind, space::tile_px(&self.doc.space, &src, tl, t, 0)) {
                    let p = space::xform_tile(&p0, self.ss.rot, self.ss.flip, self.ss.scale);
                    let th = img_tex(&ctx, "ws-hover", &p, false);
                    let a = w2s((b.x + gx * *grid as i64) as f64, (b.y + gy * *grid as i64) as f64);
                    let r = Rect::from_min_size(a, Vec2::new(p.w as f32 * z as f32, p.h as f32 * z as f32));
                    painter.image(th.id(), r, uv, Color32::from_white_alpha(140));
                    painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_rgb(0x7c, 0xff, 0x8a)), StrokeKind::Middle);
                }
            }
        }
        if self.doc.space.boards.is_empty() {
            painter.text(avail.center(), egui::Align2::CENTER_CENTER, "오른쪽에서 보드를 더해요", egui::FontId::proportional(14.0), Color32::GRAY);
        }
        if self.ss.playing && any_moving {
            ctx.request_repaint();
        }
        if let Some(p) = hover_pos {
            let (x, y) = s2w(p);
            self.hover = Some((x.floor() as i32, y.floor() as i32));
        }
    }

    /// 텍스처 보드는 칸, 레벨 보드는 타일
    fn ss_paint(&mut self, i: usize, x: i64, y: i64, erase: bool, first: bool) {
        let tool = self.ss.tool;
        let b = self.doc.space.boards[i].clone();
        if tool == STool::Pick {
            if matches!(b.kind, Kind::Map { .. }) {
                return;
            }
            let src = src!(self);
            if let Some(p) = space::board_px(&self.doc.space, &src, &b, self.ss.t, 0) {
                if x >= 0 && y >= 0 && (x as usize) < p.w && (y as usize) < p.h {
                    let c = p.px[y as usize * p.w + x as usize];
                    if c[3] > 0 {
                        self.set_primary([c[0], c[1], c[2], 255], false);
                        self.status = format!("주색: {}", color::hex(c));
                    }
                }
            }
            return;
        }
        match &b.kind {
            Kind::Pix { w, h, .. } => {
                let (w, h) = (*w, *h);
                let c = if erase { [0u8; 4] } else { self.primary };
                let last = match &self.ss.drag {
                    Some(SDrag::Paint { last, .. }) => *last,
                    _ => None,
                };
                // 빠르게 끌어도 끊기지 않게 지난 점부터 선으로 이어요
                let (x0, y0) = if first { (x, y) } else { last.unwrap_or((x, y)) };
                let n = (x - x0).abs().max((y - y0).abs()).max(1);
                let mut cells = vec![];
                for k in 0..=n {
                    let px = x0 + ((x - x0) as f64 * k as f64 / n as f64).round() as i64;
                    let py = y0 + ((y - y0) as f64 * k as f64 / n as f64).round() as i64;
                    if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                        cells.push(py as usize * w + px as usize);
                    }
                }
                let differs = matches!(&self.doc.space.boards[i].kind, Kind::Pix { px, .. } if cells.iter().any(|q| px[*q] != c));
                if let Some(SDrag::Paint { last, .. }) = &mut self.ss.drag {
                    *last = Some((x, y));
                }
                if !differs {
                    return;
                }
                self.ss_push_once();
                if let Kind::Pix { px, .. } = &mut self.doc.space.boards[i].kind {
                    for q in cells {
                        px[q] = c;
                    }
                }
                self.ss_changed();
            }
            Kind::Map { grid, act, layers, .. } => {
                let (gx, gy) = (x.div_euclid(*grid as i64), y.div_euclid(*grid as i64));
                let li = layers.iter().position(|l| Some(&l.id) == act.as_ref()).unwrap_or(0);
                if layers.is_empty() {
                    return;
                }
                let prev = match &self.ss.drag {
                    Some(SDrag::Paint { last, .. }) => *last,
                    _ => None,
                };
                if !first && prev == Some((gx, gy)) {
                    return;
                }
                if let Some(SDrag::Paint { last, .. }) = &mut self.ss.drag {
                    *last = Some((gx, gy));
                }
                let ci = layers[li].cells.iter().position(|c| c.x == gx && c.y == gy);
                let cell = if erase {
                    if ci.is_none() {
                        return;
                    }
                    None
                } else {
                    let Some(t) = self.ss.tile.clone() else {
                        self.status = "먼저 오른쪽 타일 목록에서 타일을 골라요".into();
                        return;
                    };
                    Some(MapCell { x: gx, y: gy, t, rot: self.ss.rot, fx: self.ss.flip, s: self.ss.scale })
                };
                self.ss_push_once();
                if let Kind::Map { layers, .. } = &mut self.doc.space.boards[i].kind {
                    let cells = &mut layers[li].cells;
                    match (cell, ci) {
                        (None, Some(ci)) => {
                            cells.remove(ci);
                        }
                        (Some(c), Some(ci)) => cells[ci] = c,
                        (Some(c), None) => cells.push(c),
                        _ => {}
                    }
                }
                self.ss_changed();
            }
            Kind::Cur => {
                if first {
                    self.status = "이 보드는 그리기 화면의 그림이에요. '그리기에서 열기'로 고쳐요".into();
                }
            }
            _ => {
                if first {
                    self.status = "이 보드는 여기서 그릴 수 없어요".into();
                }
            }
        }
    }

    fn ss_rect_done(&mut self, bid: &str, r: (i64, i64, usize, usize)) {
        let Some(b) = self.doc.space.board(bid).cloned() else { return };
        let (bw, bh) = self.ss_size(&b);
        let (x, y, w, h) = r;
        if self.ss.tool == STool::Slice {
            let (x, y, w, h) = if w <= 1 && h <= 1 { (0, 0, bw, bh) } else { (x, y, w, h) };
            let n = self.doc.space.slices.iter().filter(|s| s.board == b.id).count() + 1;
            let base = b.name.split_whitespace().collect::<Vec<_>>().join("_");
            let base = if base.is_empty() { "slice".to_string() } else { base };
            let name = if n > 1 { format!("{base}_{n}") } else { base };
            let fmt = if self.ss_moving(&b) { "gif" } else { "png" };
            self.ss_push();
            let s = Slice { id: crate::vector::new_id("s"), name: name.clone(), board: b.id.clone(), x, y, w, h, fmt: fmt.into(), k: 4 };
            self.ss.sel = Some(SSel::Slice(s.id.clone(), b.id.clone()));
            self.doc.space.slices.push(s);
            self.ss.tab = 1;
            self.status = format!("슬라이스 '{name}' ({w}×{h})를 만들었어요. 이름은 오른쪽 목록에서 바꿔요");
        } else if self.ss.tool == STool::Tile {
            if matches!(b.kind, Kind::Map { .. }) {
                self.status = "타일 원본은 그림·텍스처·동작 보드에서 골라요".into();
                return;
            }
            let g = self.ss.tile_g.max(1);
            let (x, y, w, h) = if w <= 1 && h <= 1 {
                (x.div_euclid(g as i64) * g as i64, y.div_euclid(g as i64) * g as i64, g, g)
            } else {
                (x, y, w, h)
            };
            let n = self.ss.tile_n.clamp(1, 16);
            self.ss_push();
            let tl = Tile {
                id: crate::vector::new_id("t"),
                name: format!("타일 {}", self.doc.space.tiles.len() + 1),
                src: TileSrc { board: b.id.clone(), x, y, w, h },
                n,
                d: self.ss.tile_d.clamp(40, 2000),
            };
            self.ss.tile = Some(tl.id.clone());
            self.doc.space.tiles.push(tl);
            self.ss.tab = 2;
            self.status = format!("타일로 등록했어요 ({w}×{h}{})", if n > 1 { format!(", {n}장 애니메이션") } else { String::new() });
        }
    }

    // ---------- 오른쪽 패널 ----------

    fn ss_thumb(&mut self, ctx: &egui::Context, key: &str, img: impl FnOnce(&Self) -> Option<Img>, tk: i64) -> Option<TextureHandle> {
        let k = (self.ss.gen, tk);
        if let Some((th, kk)) = self.ss.thumbs.get(key) {
            if *kk == k {
                return Some(th.clone());
            }
        }
        let i = img(self)?;
        let th = img_tex(ctx, &format!("wsth-{key}"), &i, true);
        self.ss.thumbs.insert(key.to_string(), (th.clone(), k));
        Some(th)
    }

    pub(super) fn space_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, t) in ["보드", "슬라이스", "타일·레벨"].iter().enumerate() {
                if ui.selectable_label(self.ss.tab == i as u8, *t).clicked() {
                    self.ss.tab = i as u8;
                }
            }
        });
        ui.separator();
        match self.ss.tab {
            0 => self.ss_boards_ui(ui),
            1 => self.ss_slices_ui(ui),
            _ => self.ss_tiles_ui(ui),
        }
    }

    fn ss_boards_ui(&mut self, ui: &mut egui::Ui) {
        ui.label("보드 더하기");
        if ui.button("＋ 지금 그림").clicked() {
            let name = self.work_name();
            self.ss_place(Board { id: crate::vector::new_id("b"), name, x: 0, y: 0, kind: Kind::Cur });
        }
        if !self.doc.anims.is_empty() {
            ui.horizontal(|ui| {
                self.ss.add_anim = self.ss.add_anim.min(self.doc.anims.len() - 1);
                egui::ComboBox::from_id_salt("ws-anim")
                    .selected_text(self.doc.anims[self.ss.add_anim].name.clone())
                    .show_ui(ui, |ui| {
                        for (i, a) in self.doc.anims.iter().enumerate() {
                            ui.selectable_value(&mut self.ss.add_anim, i, a.name.clone());
                        }
                    });
                if ui.button("＋ 동작").clicked() {
                    let a = &self.doc.anims[self.ss.add_anim];
                    let (id, an) = (a.id.clone(), a.name.clone());
                    let name = format!("{} {}", self.work_name(), an);
                    self.ss_place(Board { id: crate::vector::new_id("b"), name, x: 0, y: 0, kind: Kind::Anim { anim: id } });
                }
            });
        }
        if ui.button("＋ 다른 작업 파일…").on_hover_text("다른 .dotpj 작업의 그림을 보드로 놓아요").clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("도트 공방 작업", &[PROJECT_EXT]).pick_file() {
                let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("작업").to_string();
                let path = p.to_string_lossy().to_string();
                self.ss.works.remove(&path);
                self.ss_place(Board { id: crate::vector::new_id("b"), name, x: 0, y: 0, kind: Kind::Work { path } });
            }
        }
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.ss.pix_w).range(4..=256));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut self.ss.pix_h).range(4..=256));
            if ui.button("＋ 빈 텍스처").clicked() {
                let (w, h) = (self.ss.pix_w.clamp(4, 256), self.ss.pix_h.clamp(4, 256));
                let n = self.doc.space.boards.iter().filter(|b| matches!(b.kind, Kind::Pix { .. })).count() + 1;
                self.ss_place(Board {
                    id: crate::vector::new_id("b"),
                    name: format!("텍스처 {n}"),
                    x: 0,
                    y: 0,
                    kind: Kind::Pix { w, h, px: vec![[0; 4]; w * h] },
                });
            }
        });
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.ss.map_w).range(1..=64)).on_hover_text("가로 칸");
            ui.label("×");
            ui.add(egui::DragValue::new(&mut self.ss.map_h).range(1..=64)).on_hover_text("세로 칸");
            egui::ComboBox::from_id_salt("ws-mapg").width(48.0).selected_text(format!("{}px", self.ss.map_g)).show_ui(ui, |ui| {
                for g in [8, 16, 32] {
                    ui.selectable_value(&mut self.ss.map_g, g, format!("{g}px"));
                }
            });
            if ui.button("＋ 레벨").clicked() {
                let n = self.doc.space.boards.iter().filter(|b| matches!(b.kind, Kind::Map { .. })).count() + 1;
                let b = space::new_map(
                    crate::vector::new_id("b"),
                    format!("레벨 {n}"),
                    self.ss.map_w.clamp(1, 64),
                    self.ss.map_h.clamp(1, 64),
                    self.ss.map_g,
                );
                self.ss_place(b);
                self.ss.tool = STool::Draw;
                self.ss.tab = 2;
            }
        });
        ui.separator();
        if self.doc.space.boards.is_empty() {
            ui.weak("보드가 없어요");
        }
        let mut act: Option<(usize, u8)> = None;
        let mut renamed = false;
        let sel = self.ss.sel.clone();
        let n = self.doc.space.boards.len();
        for i in 0..n {
            let b = &self.doc.space.boards[i];
            let (w, h) = self.ss_size(b);
            let on = sel == Some(SSel::Board(b.id.clone()));
            let kind = b.kind_name();
            let (is_cur, is_anim, is_map) =
                (matches!(b.kind, Kind::Cur), matches!(b.kind, Kind::Anim { .. }), matches!(b.kind, Kind::Map { .. }));
            egui::Frame::group(ui.style()).fill(if on { ui.visuals().selection.bg_fill.gamma_multiply(0.3) } else { Color32::TRANSPARENT }).show(ui, |ui| {
                let b = &mut self.doc.space.boards[i];
                ui.horizontal(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut b.name).desired_width(140.0)).changed() {
                        renamed = true;
                    }
                    ui.weak(format!("{kind} · {w}×{h}"));
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("보기").clicked() {
                        act = Some((i, 0));
                    }
                    if (is_cur || is_anim) && ui.small_button("그리기에서 열기").clicked() {
                        act = Some((i, 1));
                    }
                    if !is_map && ui.small_button("전체 슬라이스").clicked() {
                        act = Some((i, 2));
                    }
                    if ui.small_button("빼기").clicked() {
                        act = Some((i, 3));
                    }
                });
            });
        }
        if renamed {
            self.doc.dirty = true;
        }
        if let Some((i, a)) = act {
            let b = self.doc.space.boards[i].clone();
            match a {
                0 => {
                    self.ss.sel = Some(SSel::Board(b.id.clone()));
                    self.ss_focus(&b.id);
                }
                1 => {
                    if let Kind::Anim { anim } = &b.kind {
                        if let Some(k) = self.doc.anims.iter().position(|a| a.id == *anim) {
                            self.an.cur = k;
                            self.an.fi = 0;
                        }
                        self.set_mode(anim_ui::Mode::Anim);
                    } else {
                        self.set_mode(anim_ui::Mode::Draw);
                    }
                }
                2 => {
                    let (w, h) = self.ss_size(&b);
                    let fmt = if self.ss_moving(&b) { "gif" } else { "png" };
                    self.ss_push();
                    let name = b.name.split_whitespace().collect::<Vec<_>>().join("_");
                    self.doc.space.slices.push(Slice {
                        id: crate::vector::new_id("s"),
                        name,
                        board: b.id.clone(),
                        x: 0,
                        y: 0,
                        w,
                        h,
                        fmt: fmt.into(),
                        k: 4,
                    });
                    self.ss.tab = 1;
                }
                _ => {
                    self.ss.sel = Some(SSel::Board(b.id.clone()));
                    self.ss_delete_sel();
                }
            }
        }
    }

    fn ss_slices_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.doc.space.slices.is_empty() {
            ui.weak("슬라이스 도구(K)로 보드 위를 끌어서 내보낼 영역을 만들어요. 한 번 누르면 보드 전체예요.");
            return;
        }
        if ui.button("모두 ZIP으로 내보내기").clicked() {
            let src = src!(self);
            let mut files = vec![];
            let mut errs = vec![];
            for s in &self.doc.space.slices {
                match space::slice_file(&self.doc.space, &src, s) {
                    Ok(f) => files.push(f),
                    Err(e) => errs.push(e),
                }
            }
            if !files.is_empty() {
                let zip = crate::animio::make_zip(&files);
                self.ss_write(Ok(zip), "slices.zip", "ZIP", &["zip"]);
            }
            if !errs.is_empty() {
                self.status = errs.join(" / ");
            }
        }
        ui.separator();
        let n = self.doc.space.slices.len();
        let mut act: Option<(usize, u8)> = None;
        let mut changed = false;
        let t = self.ss.t;
        for i in 0..n {
            let s = self.doc.space.slices[i].clone();
            let Some(b) = self.doc.space.board(&s.board).cloned() else { continue };
            let fr = space::board_frames(&self.doc.space, &src!(self), &b, 0);
            let th = self.ss_thumb(&ctx, &s.id, |me| space::slice_px(&me.doc.space, &src!(me), &s, t), tkey(&fr, t));
            let on = matches!(&self.ss.sel, Some(SSel::Slice(id, _)) if *id == s.id);
            egui::Frame::group(ui.style()).fill(if on { ui.visuals().selection.bg_fill.gamma_multiply(0.3) } else { Color32::TRANSPARENT }).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(th) = &th {
                        let k = (40.0 / s.w.max(s.h) as f32).min(4.0);
                        let r = ui.add(egui::Image::new((th.id(), Vec2::new(s.w as f32 * k, s.h as f32 * k))).sense(Sense::click()));
                        if r.clicked() {
                            act = Some((i, 0));
                        }
                    }
                    ui.vertical(|ui| {
                        let sl = &mut self.doc.space.slices[i];
                        if ui.add(egui::TextEdit::singleline(&mut sl.name).desired_width(130.0)).changed() {
                            sl.name = sl.name.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
                            changed = true;
                        }
                        let frames = if fr.len() > 1 { format!(" · {}장", fr.len()) } else { String::new() };
                        ui.weak(format!("{} · {}×{}{}", b.name, s.w, s.h, frames));
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    let sl = &mut self.doc.space.slices[i];
                    egui::ComboBox::from_id_salt(("ws-fmt", i)).width(70.0).selected_text(match sl.fmt.as_str() {
                        "gif" => "GIF",
                        "sheet" => "시트 PNG",
                        _ => "PNG",
                    }).show_ui(ui, |ui| {
                        for (v, t) in [("png", "PNG"), ("gif", "GIF"), ("sheet", "시트 PNG")] {
                            if ui.selectable_label(sl.fmt == v, t).clicked() {
                                sl.fmt = v.into();
                                changed = true;
                            }
                        }
                    });
                    egui::ComboBox::from_id_salt(("ws-k", i)).width(44.0).selected_text(format!("{}×", sl.k.max(1))).show_ui(ui, |ui| {
                        for k in [1, 2, 4, 8] {
                            if ui.selectable_label(sl.k == k, format!("{k}×")).clicked() {
                                sl.k = k;
                                changed = true;
                            }
                        }
                    });
                    if ui.small_button("내보내기").clicked() {
                        act = Some((i, 1));
                    }
                    if ui.small_button("타일로").on_hover_text("이 영역을 타일로 등록해요").clicked() {
                        act = Some((i, 2));
                    }
                    if ui.small_button("빼기").clicked() {
                        act = Some((i, 3));
                    }
                });
            });
        }
        if changed {
            self.doc.dirty = true;
        }
        if let Some((i, a)) = act {
            let s = self.doc.space.slices[i].clone();
            match a {
                0 => {
                    self.ss.sel = Some(SSel::Slice(s.id.clone(), s.board.clone()));
                    self.ss_focus(&s.board);
                }
                1 => {
                    let r = space::slice_file(&self.doc.space, &src!(self), &s);
                    match r {
                        Ok((name, data)) => {
                            let ext = name.rsplit('.').next().unwrap_or("png").to_string();
                            self.ss_write(Ok(data), &name, &ext.to_uppercase(), &[ext.as_str()]);
                        }
                        Err(e) => self.status = e,
                    }
                }
                2 => {
                    let is_map = self.doc.space.board(&s.board).is_some_and(|b| matches!(b.kind, Kind::Map { .. }));
                    if is_map {
                        self.status = "타일 원본은 그림·텍스처·동작 보드에서 골라요".into();
                    } else {
                        self.ss_push();
                        let tl = Tile {
                            id: crate::vector::new_id("t"),
                            name: s.name.clone(),
                            src: TileSrc { board: s.board.clone(), x: s.x, y: s.y, w: s.w, h: s.h },
                            n: 1,
                            d: 150,
                        };
                        self.ss.tile = Some(tl.id.clone());
                        self.doc.space.tiles.push(tl);
                        self.ss.tab = 2;
                    }
                }
                _ => {
                    self.ss.sel = Some(SSel::Slice(s.id.clone(), s.board.clone()));
                    self.ss_delete_sel();
                }
            }
        }
    }

    fn ss_write(&mut self, data: Result<Vec<u8>, String>, name: &str, kind: &str, ext: &[&str]) {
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

    fn ss_map_idx(&self) -> Option<usize> {
        let sp = &self.doc.space;
        let sel = match &self.ss.sel {
            Some(SSel::Board(b)) | Some(SSel::Slice(_, b)) => sp.boards.iter().position(|x| x.id == *b && matches!(x.kind, Kind::Map { .. })),
            None => None,
        };
        sel.or_else(|| sp.boards.iter().position(|b| matches!(b.kind, Kind::Map { .. })))
    }

    fn ss_tiles_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.label("새 타일");
        ui.horizontal(|ui| {
            ui.label("격자");
            egui::ComboBox::from_id_salt("ws-tg").width(52.0).selected_text(format!("{}px", self.ss.tile_g)).show_ui(ui, |ui| {
                for g in [8, 16, 32] {
                    ui.selectable_value(&mut self.ss.tile_g, g, format!("{g}px"));
                }
            });
            ui.label("장 수");
            ui.add(egui::DragValue::new(&mut self.ss.tile_n).range(1..=16));
            ui.label("ms");
            ui.add(egui::DragValue::new(&mut self.ss.tile_d).range(40..=2000));
        });
        ui.weak("타일 만들기(T)로 보드 위를 끌어요. 한 번 누르면 격자 한 칸, Shift는 격자에 맞춰요. 장 수가 2 이상이면 오른쪽으로 이어진 칸이 애니메이션이 돼요.");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("돌리기");
            for r in [0, 90, 180, 270] {
                ui.selectable_value(&mut self.ss.rot, r, format!("{r}°"));
            }
        });
        ui.horizontal(|ui| {
            ui.label("크기");
            for s in [1, 2, 3, 4] {
                ui.selectable_value(&mut self.ss.scale, s, format!("{s}×"));
            }
            ui.checkbox(&mut self.ss.flip, "뒤집기");
        });
        let t = self.ss.t;
        let tiles = self.doc.space.tiles.clone();
        if tiles.is_empty() {
            ui.weak("타일이 없어요");
        }
        ui.horizontal_wrapped(|ui| {
            for tl in &tiles {
                let fr: Vec<(f64, f64)> = if tl.n > 1 { (0..tl.n).map(|k| (k as f64 * tl.d as f64, tl.d as f64)).collect() } else { vec![] };
                let th = self.ss_thumb(&ctx, &format!("t-{}", tl.id), |me| space::tile_px(&me.doc.space, &src!(me), tl, t, 0), tkey(&fr, t));
                let on = self.ss.tile.as_deref() == Some(tl.id.as_str());
                ui.vertical(|ui| {
                    let size = Vec2::splat(40.0);
                    let r = match &th {
                        Some(th) => {
                            let k = (40.0 / tl.src.w.max(tl.src.h) as f32).min(4.0);
                            ui.add(egui::Image::new((th.id(), Vec2::new(tl.src.w as f32 * k, tl.src.h as f32 * k))).sense(Sense::click()))
                        }
                        None => ui.allocate_response(size, Sense::click()),
                    };
                    if on {
                        ui.painter().rect_stroke(r.rect.expand(2.0), 2.0, Stroke::new(2.0, Color32::from_rgb(0x7c, 0xff, 0x8a)), StrokeKind::Outside);
                    }
                    let r = r.on_hover_text(format!("{} · {}×{}", tl.name, tl.src.w, tl.src.h));
                    if r.clicked() {
                        self.ss.tile = Some(tl.id.clone());
                        if self.ss.tool != STool::Draw {
                            self.ss.tool = STool::Draw;
                        }
                    }
                    ui.small(if tl.n > 1 { format!("{} ({}장)", tl.name, tl.n) } else { tl.name.clone() });
                });
            }
        });
        if ui.add_enabled(self.ss.tile.is_some(), egui::Button::new("고른 타일 지우기")).clicked() {
            let id = self.ss.tile.take().unwrap();
            self.ss_push();
            let sp = &mut self.doc.space;
            sp.tiles.retain(|t| t.id != id);
            for b in &mut sp.boards {
                if let Kind::Map { layers, .. } = &mut b.kind {
                    for l in layers {
                        l.cells.retain(|c| c.t != id);
                    }
                }
            }
        }
        // 레벨 레이어
        let Some(mi) = self.ss_map_idx() else { return };
        ui.separator();
        ui.label(format!("레벨 레이어 · {}", self.doc.space.boards[mi].name));
        let mut op: Option<u8> = None;
        let mut vis_toggle: Option<usize> = None;
        let mut pick: Option<String> = None;
        if let Kind::Map { layers, act, .. } = &mut self.doc.space.boards[mi].kind {
            for (k, l) in layers.iter_mut().enumerate().rev() {
                ui.horizontal(|ui| {
                    if ui.small_button(if l.vis { "보임" } else { "숨김" }).clicked() {
                        vis_toggle = Some(k);
                    }
                    let on = act.as_deref() == Some(l.id.as_str());
                    if ui.selectable_label(on, format!("{} · {}개", l.name, l.cells.len())).clicked() {
                        pick = Some(l.id.clone());
                    }
                });
            }
            if let Some(id) = pick {
                *act = Some(id);
            }
        }
        ui.horizontal(|ui| {
            for (i, t) in ["＋ 더하기", "▲ 위로", "▼ 아래로", "지우기"].iter().enumerate() {
                if ui.small_button(*t).clicked() {
                    op = Some(i as u8);
                }
            }
        });
        if let Some(k) = vis_toggle {
            self.ss_push();
            if let Kind::Map { layers, .. } = &mut self.doc.space.boards[mi].kind {
                layers[k].vis = !layers[k].vis;
            }
        }
        if let Some(o) = op {
            self.ss_push();
            if let Kind::Map { layers, act, .. } = &mut self.doc.space.boards[mi].kind {
                let i = layers.iter().position(|l| Some(&l.id) == act.as_ref());
                match (o, i) {
                    (0, _) => {
                        let l = MapLayer { id: crate::vector::new_id("m"), name: format!("레이어 {}", layers.len() + 1), vis: true, cells: vec![] };
                        let at = i.map_or(layers.len(), |i| i + 1);
                        *act = Some(l.id.clone());
                        layers.insert(at, l);
                    }
                    (1, Some(i)) if i + 1 < layers.len() => layers.swap(i, i + 1),
                    (2, Some(i)) if i > 0 => layers.swap(i, i - 1),
                    (3, Some(i)) if layers.len() > 1 => {
                        layers.remove(i);
                        *act = Some(layers[i.saturating_sub(1)].id.clone());
                    }
                    _ => {}
                }
            }
        }
    }
}
