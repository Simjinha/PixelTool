//! 그림 문서: 레이어, 되돌리기 기록, 선택 영역, 파일 저장·불러오기.

use crate::color::{over, Px, CLEAR};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 웹 버전과 같은 캔버스 한도
pub const MAX_W: usize = 4160;
pub const MAX_H: usize = 3520;

#[derive(Clone)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    /// 빈칸 잠금: 이미 칠한 칸의 색만 바꿔요.
    pub alpha_lock: bool,
    /// 칸 색. Arc라서 되돌리기 기록은 바뀐 레이어만 복사해요.
    pub px: Arc<Vec<Px>>,
}

impl Layer {
    pub fn new(name: impl Into<String>, w: usize, h: usize) -> Self {
        Self {
            name: name.into(),
            visible: true,
            opacity: 1.0,
            alpha_lock: false,
            px: Arc::new(vec![CLEAR; w * h]),
        }
    }
}

#[derive(Clone)]
pub struct Snapshot {
    pub label: String,
    w: usize,
    h: usize,
    layers: Vec<Layer>,
    active: usize,
}

/// 선택 영역: 칸마다 골랐는지(자유 모양).
#[derive(Clone)]
pub struct Selection {
    pub mask: Vec<bool>,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl Selection {
    pub fn from_mask(mask: Vec<bool>, w: usize) -> Option<Self> {
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        let mut any = false;
        for (i, m) in mask.iter().enumerate() {
            if *m {
                any = true;
                let (x, y) = (i % w, i / w);
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
        any.then_some(Self { mask, x0, y0, x1, y1 })
    }
    pub fn rect(w: usize, h: usize, x0: usize, y0: usize, x1: usize, y1: usize) -> Option<Self> {
        let mut mask = vec![false; w * h];
        for y in y0..=y1.min(h - 1) {
            for x in x0..=x1.min(w - 1) {
                mask[y * w + x] = true;
            }
        }
        Self::from_mask(mask, w)
    }
}

/// 떠 있는 조각(옮기는 중인 선택 영역 / 붙여넣은 그림)
#[derive(Clone)]
pub struct Floating {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
    pub x: i32,
    pub y: i32,
}

pub struct Document {
    pub w: usize,
    pub h: usize,
    pub layers: Vec<Layer>,
    pub active: usize,
    pub undo: Vec<Snapshot>,
    pub redo: Vec<Snapshot>,
    pub sel: Option<Selection>,
    pub floating: Option<Floating>,
    pub dirty: bool,
    /// 화면 텍스처를 통째로 다시 만들어야 하는지
    pub changed: bool,
    /// 붓질처럼 일부만 바뀌었을 때 바뀐 칸 상자 [x0, y0, x1, y1]
    pub region: Option<[usize; 4]>,
}

impl Document {
    pub fn new(w: usize, h: usize) -> Self {
        let (w, h) = (w.clamp(1, MAX_W), h.clamp(1, MAX_H));
        Self {
            w,
            h,
            layers: vec![Layer::new("레이어 1", w, h)],
            active: 0,
            undo: vec![],
            redo: vec![],
            sel: None,
            floating: None,
            dirty: false,
            changed: true,
            region: None,
        }
    }

    pub fn from_pixels(w: usize, h: usize, px: Vec<Px>, name: &str) -> Self {
        let mut d = Self::new(w, h);
        d.layers[0].name = name.to_string();
        d.layers[0].px = Arc::new(px);
        d
    }

    fn snap(&self, label: &str) -> Snapshot {
        Snapshot {
            label: label.into(),
            w: self.w,
            h: self.h,
            layers: self.layers.clone(),
            active: self.active,
        }
    }

    fn restore(&mut self, s: Snapshot) {
        self.w = s.w;
        self.h = s.h;
        self.layers = s.layers;
        self.active = s.active.min(self.layers.len() - 1);
        self.sel = None;
        self.floating = None;
        self.changed = true;
        self.dirty = true;
    }

    /// 고치기 전에 불러요. 지금 상태를 되돌리기 기록에 남겨요.
    pub fn checkpoint(&mut self, label: &str) {
        self.undo.push(self.snap(label));
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
        self.changed = true;
    }

    pub fn undo(&mut self) -> bool {
        self.commit_floating();
        if let Some(s) = self.undo.pop() {
            let label = s.label.clone();
            let mut cur = self.snap(&label);
            cur.label = label;
            self.redo.push(cur);
            self.restore(s);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(s) = self.redo.pop() {
            let cur = self.snap(&s.label);
            self.undo.push(cur);
            self.restore(s);
            true
        } else {
            false
        }
    }

    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h).then(|| y as usize * self.w + x as usize)
    }

    pub fn in_sel(&self, i: usize) -> bool {
        self.sel.as_ref().is_none_or(|s| s.mask[i])
    }

    pub fn layer(&self) -> &Layer {
        &self.layers[self.active]
    }

    pub fn active_px(&mut self) -> &mut Vec<Px> {
        self.changed = true;
        Arc::make_mut(&mut self.layers[self.active].px)
    }

    /// 고른 레이어의 한 칸에 칠해요(선택 영역·빈칸 잠금 지킴).
    pub fn put(&mut self, x: i32, y: i32, c: Px) {
        let Some(i) = self.idx(x, y) else { return };
        if !self.in_sel(i) {
            return;
        }
        let lock = self.layers[self.active].alpha_lock;
        let (x, y) = (x as usize, y as usize);
        self.region = Some(match self.region {
            Some([a, b, c, d]) => [a.min(x), b.min(y), c.max(x), d.max(y)],
            None => [x, y, x, y],
        });
        let px = Arc::make_mut(&mut self.layers[self.active].px);
        if lock {
            if px[i][3] == 0 {
                return;
            }
            px[i] = [c[0], c[1], c[2], px[i][3]];
        } else {
            px[i] = c;
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Px {
        self.idx(x, y).map_or(CLEAR, |i| self.layers[self.active].px[i])
    }

    /// 보이는 레이어를 모두 합친 그림(떠 있는 조각 포함)
    pub fn composite(&self) -> Vec<Px> {
        self.composite_rect(0, 0, self.w - 1, self.h - 1)
    }

    /// 상자 [x0..=x1, y0..=y1] 안만 합친 그림(가로 x1-x0+1칸씩 줄 순서)
    pub fn composite_rect(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> Vec<Px> {
        let rw = x1 - x0 + 1;
        let rh = y1 - y0 + 1;
        let mut out = vec![CLEAR; rw * rh];
        for (li, l) in self.layers.iter().enumerate() {
            if !l.visible || l.opacity <= 0.0 {
                continue;
            }
            for y in 0..rh {
                let row = &l.px[(y0 + y) * self.w + x0..(y0 + y) * self.w + x0 + rw];
                for (o, p) in out[y * rw..(y + 1) * rw].iter_mut().zip(row) {
                    if p[3] != 0 {
                        *o = if o[3] == 0 && l.opacity >= 1.0 {
                            *p
                        } else {
                            over(*o, *p, l.opacity)
                        };
                    }
                }
            }
            if li == self.active {
                if let Some(f) = &self.floating {
                    for fy in 0..f.h {
                        for fx in 0..f.w {
                            let p = f.px[fy * f.w + fx];
                            if p[3] == 0 {
                                continue;
                            }
                            let (tx, ty) = (f.x + fx as i32, f.y + fy as i32);
                            if tx < x0 as i32 || ty < y0 as i32 || tx > x1 as i32 || ty > y1 as i32 {
                                continue;
                            }
                            let i = (ty as usize - y0) * rw + tx as usize - x0;
                            out[i] = over(out[i], p, l.opacity);
                        }
                    }
                }
            }
        }
        out
    }

    // ---------- 레이어 ----------
    pub fn add_layer(&mut self) {
        self.commit_floating();
        self.checkpoint("새 레이어");
        let n = self.layers.len() + 1;
        self.layers
            .insert(self.active + 1, Layer::new(format!("레이어 {n}"), self.w, self.h));
        self.active += 1;
    }
    pub fn dup_layer(&mut self) {
        self.commit_floating();
        self.checkpoint("레이어 복제");
        let mut l = self.layers[self.active].clone();
        l.name = format!("{} 복사", l.name);
        self.layers.insert(self.active + 1, l);
        self.active += 1;
    }
    pub fn del_layer(&mut self) {
        if self.layers.len() <= 1 {
            return;
        }
        self.commit_floating();
        self.checkpoint("레이어 지우기");
        self.layers.remove(self.active);
        self.active = self.active.min(self.layers.len() - 1);
    }
    pub fn move_layer(&mut self, up: bool) {
        let a = self.active;
        let b = if up { a + 1 } else { a.wrapping_sub(1) };
        if b >= self.layers.len() {
            return;
        }
        self.commit_floating();
        self.checkpoint("레이어 순서");
        self.layers.swap(a, b);
        self.active = b;
    }
    pub fn merge_down(&mut self) {
        if self.active == 0 {
            return;
        }
        self.commit_floating();
        self.checkpoint("아래로 합치기");
        let top = self.layers.remove(self.active);
        self.active -= 1;
        let below = &mut self.layers[self.active];
        let px = Arc::make_mut(&mut below.px);
        if top.visible {
            for (o, p) in px.iter_mut().zip(top.px.iter()) {
                if p[3] != 0 {
                    *o = over(*o, *p, top.opacity);
                }
            }
        }
    }

    // ---------- 선택 영역 ----------
    /// 선택 영역 안을 떼어 내 떠 있는 조각으로 만들어요(옮기기 시작).
    pub fn lift(&mut self) -> bool {
        if self.floating.is_some() {
            return true;
        }
        let Some(s) = self.sel.clone() else { return false };
        self.checkpoint("옮기기");
        let (fw, fh) = (s.x1 - s.x0 + 1, s.y1 - s.y0 + 1);
        let w = self.w;
        let mut fpx = vec![CLEAR; fw * fh];
        let px = self.active_px();
        for y in 0..fh {
            for x in 0..fw {
                let i = (s.y0 + y) * w + s.x0 + x;
                if s.mask[i] {
                    fpx[y * fw + x] = px[i];
                    px[i] = CLEAR;
                }
            }
        }
        self.floating = Some(Floating {
            w: fw,
            h: fh,
            px: fpx,
            x: s.x0 as i32,
            y: s.y0 as i32,
        });
        true
    }

    /// 떠 있는 조각을 옮겨요. 선택 영역도 같이 따라가요.
    pub fn move_floating(&mut self, dx: i32, dy: i32) {
        if let Some(f) = &mut self.floating {
            f.x += dx;
            f.y += dy;
            self.changed = true;
            let f = f.clone();
            self.sel_from_floating(&f);
        }
    }

    fn sel_from_floating(&mut self, f: &Floating) {
        let mut mask = vec![false; self.w * self.h];
        for y in 0..f.h {
            for x in 0..f.w {
                if f.px[y * f.w + x][3] != 0 {
                    if let Some(i) = self.idx(f.x + x as i32, f.y + y as i32) {
                        mask[i] = true;
                    }
                }
            }
        }
        self.sel = Selection::from_mask(mask, self.w);
    }

    /// 떠 있는 조각을 고른 레이어에 내려놓아요.
    pub fn commit_floating(&mut self) {
        let Some(f) = self.floating.take() else { return };
        let w = self.w;
        let (cw, ch) = (self.w as i32, self.h as i32);
        let px = self.active_px();
        for y in 0..f.h {
            for x in 0..f.w {
                let p = f.px[y * f.w + x];
                let (tx, ty) = (f.x + x as i32, f.y + y as i32);
                if p[3] != 0 && tx >= 0 && ty >= 0 && tx < cw && ty < ch {
                    px[ty as usize * w + tx as usize] = p;
                }
            }
        }
        self.changed = true;
    }

    pub fn copy_sel(&self) -> Option<Floating> {
        if let Some(f) = &self.floating {
            return Some(f.clone());
        }
        let s = self.sel.as_ref()?;
        let (fw, fh) = (s.x1 - s.x0 + 1, s.y1 - s.y0 + 1);
        let mut px = vec![CLEAR; fw * fh];
        for y in 0..fh {
            for x in 0..fw {
                let i = (s.y0 + y) * self.w + s.x0 + x;
                if s.mask[i] {
                    px[y * fw + x] = self.layer().px[i];
                }
            }
        }
        Some(Floating {
            w: fw,
            h: fh,
            px,
            x: s.x0 as i32,
            y: s.y0 as i32,
        })
    }

    pub fn paste(&mut self, f: Floating) {
        self.commit_floating();
        self.checkpoint("붙여넣기");
        self.floating = Some(f.clone());
        self.sel_from_floating(&f);
        self.changed = true;
    }

    pub fn clear_sel_area(&mut self, label: &str) {
        if self.floating.take().is_some() {
            self.changed = true;
            self.sel = None;
            return;
        }
        if self.sel.is_none() {
            return;
        }
        self.checkpoint(label);
        let s = self.sel.clone().unwrap();
        let px = self.active_px();
        for (i, m) in s.mask.iter().enumerate() {
            if *m {
                px[i] = CLEAR;
            }
        }
    }

    pub fn fill_sel(&mut self, c: Px) {
        self.commit_floating();
        let Some(s) = self.sel.clone() else { return };
        self.checkpoint("선택 영역 채우기");
        let px = self.active_px();
        for (i, m) in s.mask.iter().enumerate() {
            if *m {
                px[i] = c;
            }
        }
    }

    /// 좌우(horizontal=true) / 상하 뒤집기. 선택 영역이 있으면 그 안만, 없으면 레이어 전체.
    pub fn flip(&mut self, horizontal: bool) {
        self.lift_or_whole();
        if let Some(f) = &mut self.floating {
            let (w, h) = (f.w, f.h);
            let old = f.px.clone();
            for y in 0..h {
                for x in 0..w {
                    let (sx, sy) = if horizontal { (w - 1 - x, y) } else { (x, h - 1 - y) };
                    f.px[y * w + x] = old[sy * w + sx];
                }
            }
            let f = f.clone();
            self.sel_from_floating(&f);
        }
        self.changed = true;
    }

    /// 선택 영역이 없으면 레이어 전체를 고른 다음 떼어 내요.
    fn lift_or_whole(&mut self) {
        if self.sel.is_none() && self.floating.is_none() {
            self.sel = Selection::rect(self.w, self.h, 0, 0, self.w - 1, self.h - 1);
        }
        self.lift();
    }

    pub fn select_all(&mut self) {
        self.commit_floating();
        self.sel = Selection::rect(self.w, self.h, 0, 0, self.w - 1, self.h - 1);
    }

    pub fn deselect(&mut self) {
        self.commit_floating();
        self.sel = None;
        self.changed = true;
    }

    pub fn invert_sel(&mut self) {
        self.commit_floating();
        let mask = match &self.sel {
            Some(s) => s.mask.iter().map(|m| !m).collect(),
            None => vec![true; self.w * self.h],
        };
        self.sel = Selection::from_mask(mask, self.w);
    }

    // ---------- 캔버스 크기 ----------
    /// 캔버스 크기 바꾸기. (ax, ay) = 기준(0=왼쪽/위, 1=가운데, 2=오른쪽/아래)
    pub fn resize_canvas(&mut self, nw: usize, nh: usize, ax: usize, ay: usize) {
        let (nw, nh) = (nw.clamp(1, MAX_W), nh.clamp(1, MAX_H));
        if nw == self.w && nh == self.h {
            return;
        }
        self.commit_floating();
        self.checkpoint("캔버스 크기");
        let ox = (nw as i64 - self.w as i64) * ax as i64 / 2;
        let oy = (nh as i64 - self.h as i64) * ay as i64 / 2;
        for l in &mut self.layers {
            let mut px = vec![CLEAR; nw * nh];
            for y in 0..self.h {
                let ty = y as i64 + oy;
                if ty < 0 || ty >= nh as i64 {
                    continue;
                }
                for x in 0..self.w {
                    let tx = x as i64 + ox;
                    if tx >= 0 && tx < nw as i64 {
                        px[ty as usize * nw + tx as usize] = l.px[y * self.w + x];
                    }
                }
            }
            l.px = Arc::new(px);
        }
        self.w = nw;
        self.h = nh;
        self.sel = None;
    }

    /// 그림 크기를 정수 배로 키우거나 줄이기(가까운 칸, 새 색 없음)
    pub fn scale_image(&mut self, nw: usize, nh: usize) {
        let (nw, nh) = (nw.clamp(1, MAX_W), nh.clamp(1, MAX_H));
        self.commit_floating();
        self.checkpoint("그림 크기");
        for l in &mut self.layers {
            let mut px = vec![CLEAR; nw * nh];
            for y in 0..nh {
                let sy = y * self.h / nh;
                for x in 0..nw {
                    px[y * nw + x] = l.px[sy * self.w + x * self.w / nw];
                }
            }
            l.px = Arc::new(px);
        }
        self.w = nw;
        self.h = nh;
        self.sel = None;
    }

    /// 그림에 쓴 색(많이 쓴 순)
    pub fn used_colors(&self, limit: usize) -> Vec<(Px, usize)> {
        let mut m: std::collections::HashMap<Px, usize> = Default::default();
        for p in self.composite() {
            if p[3] != 0 {
                *m.entry(p).or_default() += 1;
            }
        }
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(limit);
        v
    }
}

// ---------- 파일 ----------

#[derive(Serialize, Deserialize)]
struct LayerFile {
    name: String,
    visible: bool,
    opacity: f32,
    #[serde(default)]
    alpha_lock: bool,
    /// RGBA 칸 색을 base64로
    rgba: String,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectFile {
    format: String,
    version: u32,
    w: usize,
    h: usize,
    active: usize,
    layers: Vec<LayerFile>,
    #[serde(default)]
    pub palette: Vec<String>,
}

pub const PROJECT_EXT: &str = "dotpj";

impl Document {
    pub fn to_project(&self, palette: &[Px]) -> ProjectFile {
        let b64 = base64::engine::general_purpose::STANDARD;
        ProjectFile {
            format: "dot-gongbang".into(),
            version: 1,
            w: self.w,
            h: self.h,
            active: self.active,
            layers: self
                .layers
                .iter()
                .map(|l| LayerFile {
                    name: l.name.clone(),
                    visible: l.visible,
                    opacity: l.opacity,
                    alpha_lock: l.alpha_lock,
                    rgba: b64.encode(l.px.iter().flatten().copied().collect::<Vec<u8>>()),
                })
                .collect(),
            palette: palette.iter().map(|c| crate::color::hex(*c)).collect(),
        }
    }

    pub fn from_project(p: &ProjectFile) -> Result<Self, String> {
        if p.w == 0 || p.h == 0 || p.w > MAX_W || p.h > MAX_H {
            return Err(format!("캔버스 크기가 너무 커요: {}×{}", p.w, p.h));
        }
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut d = Document::new(p.w, p.h);
        d.layers.clear();
        for lf in &p.layers {
            let raw = b64.decode(&lf.rgba).map_err(|e| e.to_string())?;
            if raw.len() != p.w * p.h * 4 {
                return Err(format!("레이어 '{}'의 칸 수가 맞지 않아요", lf.name));
            }
            let px = raw.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
            d.layers.push(Layer {
                name: lf.name.clone(),
                visible: lf.visible,
                opacity: lf.opacity.clamp(0.0, 1.0),
                alpha_lock: lf.alpha_lock,
                px: Arc::new(px),
            });
        }
        if d.layers.is_empty() {
            d.layers.push(Layer::new("레이어 1", p.w, p.h));
        }
        d.active = p.active.min(d.layers.len() - 1);
        Ok(d)
    }

    pub fn save_project(&self, path: &std::path::Path, palette: &[Px]) -> Result<(), String> {
        let s = serde_json::to_string(&self.to_project(palette)).map_err(|e| e.to_string())?;
        std::fs::write(path, s).map_err(|e| e.to_string())
    }

    pub fn load_project(path: &std::path::Path) -> Result<(Self, Vec<Px>), String> {
        let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let p: ProjectFile = serde_json::from_str(&s).map_err(|e| format!("작업 파일을 읽지 못했어요: {e}"))?;
        let pal = p.palette.iter().filter_map(|h| crate::color::unhex(h)).collect();
        Ok((Self::from_project(&p)?, pal))
    }

    /// PNG로 내보내기. scale = 배율(1이면 원래 크기)
    pub fn export_png(&self, path: &std::path::Path, scale: usize) -> Result<(), String> {
        let scale = scale.max(1);
        let c = self.composite();
        let (ow, oh) = (self.w * scale, self.h * scale);
        let mut buf = vec![0u8; ow * oh * 4];
        for y in 0..oh {
            for x in 0..ow {
                let p = c[(y / scale) * self.w + x / scale];
                buf[(y * ow + x) * 4..(y * ow + x) * 4 + 4].copy_from_slice(&p);
            }
        }
        image::save_buffer(path, &buf, ow as u32, oh as u32, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())
    }
}

/// 이미지 파일을 칸 색으로 읽어요. 너무 크면 한도 안으로 가까운 점만 골라 줄여요.
pub fn load_image(path: &std::path::Path) -> Result<(usize, usize, Vec<Px>), String> {
    let img = image::open(path).map_err(|e| format!("이미지를 열지 못했어요: {e}"))?.to_rgba8();
    let (mut w, mut h) = (img.width() as usize, img.height() as usize);
    let mut px: Vec<Px> = img.pixels().map(|p| p.0).collect();
    // 크게 키워 저장한 도트(같은 색이 n칸씩 이어짐)는 원래 크기로 되돌려요.
    let k = detect_upscale(w, h, &px);
    if k > 1 {
        let (nw, nh) = (w / k, h / k);
        px = (0..nw * nh).map(|i| px[(i / nw) * k * w + (i % nw) * k]).collect();
        w = nw;
        h = nh;
    }
    if w > MAX_W || h > MAX_H {
        let f = (w as f64 / MAX_W as f64).max(h as f64 / MAX_H as f64);
        let (nw, nh) = (((w as f64 / f) as usize).max(1), ((h as f64 / f) as usize).max(1));
        px = (0..nw * nh).map(|i| px[((i / nw) * h / nh) * w + (i % nw) * w / nw]).collect();
        w = nw;
        h = nh;
    }
    Ok((w, h, px))
}

/// 같은 색이 이어지는 길이들의 최대공약수 = 키운 배율
pub fn detect_upscale(w: usize, h: usize, px: &[Px]) -> usize {
    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }
    let mut g = 0;
    for y in 0..h {
        let mut run = 1;
        for x in 1..=w {
            if x < w && px[y * w + x] == px[y * w + x - 1] {
                run += 1;
            } else {
                g = gcd(g, run);
                run = 1;
                if g == 1 {
                    return 1;
                }
            }
        }
    }
    for x in 0..w {
        let mut run = 1;
        for y in 1..=h {
            if y < h && px[y * w + x] == px[(y - 1) * w + x] {
                run += 1;
            } else {
                g = gcd(g, run);
                run = 1;
                if g == 1 {
                    return 1;
                }
            }
        }
    }
    if g > 1 && w.is_multiple_of(g) && h.is_multiple_of(g) {
        g
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undo_redo_roundtrip() {
        let mut d = Document::new(4, 4);
        d.checkpoint("칠");
        d.put(1, 1, [255, 0, 0, 255]);
        assert_eq!(d.get(1, 1)[0], 255);
        assert!(d.undo());
        assert_eq!(d.get(1, 1)[3], 0);
        assert!(d.redo());
        assert_eq!(d.get(1, 1)[0], 255);
    }
    #[test]
    fn project_roundtrip() {
        let mut d = Document::new(3, 2);
        d.put(2, 1, [1, 2, 3, 255]);
        d.add_layer();
        d.put(0, 0, [9, 9, 9, 128]);
        let p = d.to_project(&[[1, 2, 3, 255]]);
        let s = serde_json::to_string(&p).unwrap();
        let p2: ProjectFile = serde_json::from_str(&s).unwrap();
        let d2 = Document::from_project(&p2).unwrap();
        assert_eq!(d2.layers.len(), 2);
        assert_eq!(d2.layers[0].px[5], [1, 2, 3, 255]);
        assert_eq!(d2.layers[1].px[0], [9, 9, 9, 128]);
    }
    #[test]
    fn move_selection() {
        let mut d = Document::new(4, 4);
        d.put(0, 0, [5, 5, 5, 255]);
        d.sel = Selection::rect(4, 4, 0, 0, 0, 0);
        d.lift();
        d.move_floating(2, 1);
        d.commit_floating();
        assert_eq!(d.get(0, 0)[3], 0);
        assert_eq!(d.get(2, 1), [5, 5, 5, 255]);
    }
    #[test]
    fn upscale_detect() {
        let mut px = vec![[0, 0, 0, 255]; 6 * 4];
        for y in 0..2 {
            for x in 0..3 {
                px[y * 6 + x] = [255, 255, 255, 255];
            }
        }
        assert_eq!(detect_upscale(6, 4, &px), 1.max(detect_upscale(6, 4, &px)));
        let mut big = vec![[0u8; 4]; 4 * 4];
        big[0] = [1, 1, 1, 255];
        big[1] = [1, 1, 1, 255];
        big[4] = [1, 1, 1, 255];
        big[5] = [1, 1, 1, 255];
        assert_eq!(detect_upscale(4, 4, &big), 2);
    }
}
