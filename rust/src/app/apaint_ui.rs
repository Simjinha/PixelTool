//! 애니메이션 그리기 도구(웹 apaint.js): 그리기 화면 도구를 동작 장(frame)에도 써요.
//! 칠하는 곳 = 지금 장 · 고른 동작 레이어. 모든 도구는 같은 길을 거쳐요:
//! ap_get(장, 레이어) → 칸 배열 A(그림 크기 w×h) → 고치기 → ap_put(장, 레이어, A).
//! - 캐릭터 레이어: A = 자세 잡은 캐릭터 + 이 장 고친 칸. 쓸 때는 자세만 잡은 그림(P0)과 다른 칸만 fr.px 에 남겨요('' = 지움).
//! - 다른 레이어: A = 그 레이어 칸. 칸이 있는 곳만 fr.ly[id](공통이면 a.ly_d[id])에 남겨요.
//! - 벡터 레이어: 칸 대신 선(paths)을 장마다 저장하고 벡터 펜으로 고쳐요.
//! 선택(sel)은 그림 좌표 마스크, 떠 있는 조각(flt)은 옮기는 동안만 살아 있어요. 복사한 조각은 그리기 화면과 같이 써요.

use super::anim_ui::ATool;
use super::*;
use crate::anim::{self, ALayer, CellData};
use crate::edit;
use crate::vector::{self, Anchor, VPath};
use std::collections::{BTreeMap, HashMap};

pub(super) struct AFlt {
    fi: usize,
    lid: String,
    under: Vec<Px>,
    px: Vec<Px>,
    m: Vec<bool>,
    p0: Option<Vec<Px>>,
    ox: i32,
    oy: i32,
    sel0: Vec<bool>,
    sig: String,
}

pub(super) enum ApDrag {
    Stroke(Box<ApS>),
    Sel { lasso: bool, op: u8, a: (i32, i32), b: (i32, i32), pts: Vec<(f64, f64)> },
    Move { a: (i32, i32), dx: i32, dy: i32, pushed: bool },
    Vec { pi: usize, k: usize, part: u8, gx: f64, gy: f64, pushed: bool, alt: bool },
}

pub(super) struct ApS {
    t: ATool,
    fi: usize,
    l: ALayer,
    a0: Vec<Px>,
    a: Vec<Px>,
    p0: Option<Vec<Px>>,
    m: Option<Vec<bool>>,
    start: (i32, i32),
    last: (i32, i32),
    c2: bool,
    fill_rect: bool,
    done: Vec<bool>,
    rm: Vec<bool>,
    sm: Option<Box<edit::Smudge>>,
    sig0: String,
}

pub(super) struct ApState {
    pub sel: Option<Vec<bool>>,
    pub(super) flt: Option<AFlt>,
    pub drag: Option<ApDrag>,
    pub sw_all: bool,
    pub cont: bool,
    vcur: Option<usize>,
    vsel: Option<(usize, usize)>,
    pub hover: Option<(i32, i32)>,
}

impl Default for ApState {
    fn default() -> Self {
        Self { sel: None, flt: None, drag: None, sw_all: false, cont: true, vcur: None, vsel: None, hover: None }
    }
}

impl ATool {
    pub fn is_ap(self) -> bool {
        !matches!(self, ATool::Pose | ATool::Pick)
    }
    pub fn is_sel(self) -> bool {
        matches!(self, ATool::Sel | ATool::Lasso | ATool::Wand)
    }
    pub fn name(self) -> &'static str {
        match self {
            ATool::Pose => "자세",
            ATool::Pen => "연필",
            ATool::Erase => "지우개",
            ATool::Pick => "스포이드",
            ATool::Fill => "채우기",
            ATool::Line => "직선",
            ATool::Rect => "사각형",
            ATool::Shade => "명암 붓",
            ATool::Sel => "사각 선택",
            ATool::Lasso => "올가미",
            ATool::Wand => "마술봉",
            ATool::Grad => "그라데이션",
            ATool::Smudge => "문지르기",
            ATool::Reduce => "색 줄이기",
            ATool::Swap => "색 바꾸기",
            ATool::VPen => "벡터 펜",
        }
    }
    fn icon(self) -> Icon {
        match self {
            ATool::Pose => Icon::Pose,
            ATool::Pen => Icon::Pencil,
            ATool::Erase => Icon::Eraser,
            ATool::Pick => Icon::Picker,
            ATool::Fill => Icon::Fill,
            ATool::Line => Icon::Line,
            ATool::Rect => Icon::Rect,
            ATool::Shade => Icon::Shade,
            ATool::Sel => Icon::Select,
            ATool::Lasso => Icon::Lasso,
            ATool::Wand => Icon::Wand,
            ATool::Grad => Icon::Grad,
            ATool::Smudge => Icon::Smudge,
            ATool::Reduce => Icon::Reduce,
            ATool::Swap => Icon::Recolor,
            ATool::VPen => Icon::VPen,
        }
    }
    /// 그리기 화면에서 같은 일을 하는 도구. 단축키를 같이 써요(자세 잡기는 애니메이션에만 있어요).
    fn twin(self) -> Option<Tool> {
        Some(match self {
            ATool::Pose => return None,
            ATool::Pen => Tool::Pencil,
            ATool::Erase => Tool::Eraser,
            ATool::Pick => Tool::Picker,
            ATool::Fill => Tool::Fill,
            ATool::Line => Tool::Line,
            ATool::Rect => Tool::Rect,
            ATool::Shade => Tool::Shade,
            ATool::Sel => Tool::Select,
            ATool::Lasso => Tool::Lasso,
            ATool::Wand => Tool::Wand,
            ATool::Grad => Tool::Grad,
            ATool::Smudge => Tool::Smudge,
            ATool::Reduce => Tool::Reduce,
            ATool::Swap => Tool::Swap,
            ATool::VPen => Tool::VPen,
        })
    }
    pub const ALL: [ATool; 16] = [
        ATool::Pose,
        ATool::Pen,
        ATool::Erase,
        ATool::Pick,
        ATool::Fill,
        ATool::Line,
        ATool::Rect,
        ATool::Shade,
        ATool::Sel,
        ATool::Lasso,
        ATool::Wand,
        ATool::Grad,
        ATool::Smudge,
        ATool::Reduce,
        ATool::Swap,
        ATool::VPen,
    ];
}

fn hexs(c: Px) -> String {
    color::hex(c)
}

impl DotApp {
    // ---------- 칠할 곳 읽기·쓰기 ----------

    pub(super) fn ap_layer(&self) -> ALayer {
        let a = self.cur_anim();
        a.layers().into_iter().find(|l| l.id == self.an.ly).unwrap_or_else(ALayer::char)
    }

    fn ap_data(&self, fi: usize, l: &ALayer) -> Option<CellData> {
        let a = self.cur_anim();
        if l.id == "char" {
            return a.frames[fi].px.clone();
        }
        if l.sh {
            a.ly_d.get(&l.id).cloned()
        } else {
            a.frames[fi].ly.as_ref().and_then(|m| m.get(&l.id)).cloned()
        }
    }

    fn ap_sig(&self, fi: usize, l: &ALayer) -> String {
        serde_json::to_string(&self.ap_data(fi, l)).unwrap_or_default()
    }

    /// (A, P0)
    pub(super) fn ap_get(&self, fi: usize, l: &ALayer) -> Option<(Vec<Px>, Option<Vec<Px>>)> {
        let r = self.an.prep.as_ref()?;
        let (w, h) = (self.doc.w, self.doc.h);
        let a = self.cur_anim();
        let fr = a.frames.get(fi)?;
        if l.id == "char" {
            let mut t = fr.clone();
            t.px = None;
            let p0 = anim::build_char(r, &t).0;
            let aa = anim::build_char(r, fr).0;
            return Some((aa, Some(p0)));
        }
        let mut out = vec![[0u8; 4]; w * h];
        if let Some(pd) = self.ap_data(fi, l) {
            if l.is_vec() {
                for (i, c) in anim::vec_cells(&pd, w, h) {
                    out[i] = c;
                }
            } else {
                for (i, c) in anim::scale_cells(&pd, w, h, false) {
                    if let Some(c) = c {
                        out[i] = [c[0], c[1], c[2], 255];
                    }
                }
            }
        }
        Some((out, None))
    }

    pub(super) fn ap_put(&mut self, fi: usize, l: &ALayer, aa: &[Px], p0: Option<&[Px]>) {
        let (w, h) = (self.doc.w, self.doc.h);
        let n = w.max(h);
        let mut d = BTreeMap::new();
        for i in 0..w * h {
            let c = aa[i];
            let k = || format!("{},{}", i % w, i / w);
            if l.id == "char" {
                let p = p0.map_or([0; 4], |p| p[i]);
                if c[3] == 0 {
                    if p[3] != 0 {
                        d.insert(k(), String::new());
                    }
                    continue;
                }
                if p == c {
                    continue;
                }
                d.insert(k(), hexs(c));
            } else if c[3] != 0 {
                d.insert(k(), hexs(c));
            }
        }
        let ci = self.an.cur;
        let a = &mut self.doc.anims[ci];
        let pd = (!d.is_empty()).then(|| CellData { n, d, paths: None });
        if l.id == "char" {
            a.frames[fi].px = pd;
        } else if l.sh {
            match pd {
                Some(p) => {
                    a.ly_d.insert(l.id.clone(), p);
                }
                None => {
                    a.ly_d.remove(&l.id);
                }
            }
        } else {
            let fr = &mut a.frames[fi];
            match pd {
                Some(p) => {
                    fr.ly.get_or_insert_with(BTreeMap::new).insert(l.id.clone(), p);
                }
                None => {
                    if let Some(m) = &mut fr.ly {
                        m.remove(&l.id);
                        if m.is_empty() {
                            fr.ly = None;
                        }
                    }
                }
            }
        }
        self.doc.dirty = true;
        self.bump();
    }

    /// 여백 포함 좌표 → 그림 좌표 (실수, 칸)
    pub(super) fn ap_pt(&self, fx: f64, fy: f64) -> (f64, f64, i32, i32) {
        let Some(c) = &self.an.comp else { return (fx, fy, fx as i32, fy as i32) };
        let s = anim::sc(self.doc.w, self.doc.h) as f64;
        let fr = &self.cur_anim().frames[self.fi()];
        let rt = fr.root.unwrap_or([0.0, 0.0]);
        let ox = c.m as f64 + (rt[0] * s + 0.5).floor();
        let oy = c.m as f64 + (rt[1] * s + 0.5).floor();
        let (px, py) = (fx - ox, fy - oy);
        (px, py, px.floor() as i32, py.floor() as i32)
    }

    fn ap_in(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.doc.w && (y as usize) < self.doc.h
    }

    /// 붓 한 번: 크기·둥근 붓·무늬·대칭(그리기 화면 설정 그대로)
    fn ap_dab(&self, m: Option<&[bool]>, x: i32, y: i32, f: &mut dyn FnMut(usize)) {
        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
        let mut cells = vec![];
        ops::stamp(x, y, self.brush, self.round, &mut cells);
        let pat = self.pattern;
        let mut put = |xx: i32, yy: i32| {
            if xx < 0 || yy < 0 || xx >= w || yy >= h || !pat.hit(xx, yy) {
                return;
            }
            let i = (yy * w + xx) as usize;
            if m.is_none_or(|m| m[i]) {
                f(i);
            }
        };
        for (xx, yy) in cells {
            put(xx, yy);
            if self.mirror_x {
                put(w - 1 - xx, yy);
            }
            if self.mirror_y {
                put(xx, h - 1 - yy);
            }
            if self.mirror_x && self.mirror_y {
                put(w - 1 - xx, h - 1 - yy);
            }
        }
    }

    fn ap_flood(&self, aa: &[Px], x: i32, y: i32, m: Option<&[bool]>) -> Vec<bool> {
        let (w, h) = (self.doc.w, self.doc.h);
        let i0 = y as usize * w + x as usize;
        let t = aa[i0];
        let same = |i: usize| (t[3] == 0 && aa[i][3] == 0) || aa[i] == t;
        let mut r = vec![false; w * h];
        r[i0] = true;
        let mut st = vec![i0];
        while let Some(i) = st.pop() {
            let (cx, cy) = ((i % w) as i32, (i / w) as i32);
            for (xx, yy) in [(cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)] {
                if xx < 0 || yy < 0 || xx as usize >= w || yy as usize >= h {
                    continue;
                }
                let j = yy as usize * w + xx as usize;
                if !r[j] && m.is_none_or(|m| m[j]) && same(j) {
                    r[j] = true;
                    st.push(j);
                }
            }
        }
        r
    }

    fn ap_same_all(&self, aa: &[Px], x: i32, y: i32) -> Vec<bool> {
        let t = aa[y as usize * self.doc.w + x as usize];
        aa.iter()
            .map(|c| (t[3] == 0 && c[3] == 0) || (t[3] != 0 && c[3] != 0 && c[0] == t[0] && c[1] == t[1] && c[2] == t[2]))
            .collect()
    }

    // ---------- 누르기 · 끌기 · 떼기 ----------

    pub(super) fn ap_press(&mut self, fx: f64, fy: f64, sec: bool, mods: &egui::Modifiers) {
        if self.an.prep.is_none() || self.doc.anims.is_empty() {
            return;
        }
        let t = self.an.tool;
        let fi = self.fi();
        let l = self.ap_layer();
        let (pfx, pfy, x, y) = self.ap_pt(fx, fy);
        if t == ATool::VPen {
            self.av_press(&l, pfx, pfy, sec, mods.alt);
            return;
        }
        if l.is_vec() {
            self.notice("벡터 레이어예요. 벡터 펜으로 고치거나 레이어를 '픽셀로 굽기'로 바꾸세요");
            return;
        }
        if !self.ap_in(x, y) && matches!(t, ATool::Pen | ATool::Erase | ATool::Fill | ATool::Shade) {
            self.notice("가는 테두리 안쪽에만 그릴 수 있어요");
        }
        if let Some(f) = &self.ap.flt {
            if f.fi != fi || f.lid != l.id || f.sig != self.ap_sig(fi, &l) {
                self.ap.flt = None;
            }
        }
        let m = self.ap.sel.clone();
        let (w, h) = (self.doc.w, self.doc.h);
        if t.is_sel() {
            let inside = self.ap_in(x, y) && {
                let i = y as usize * w + x as usize;
                match &self.ap.flt {
                    Some(f) => f.m.get(i).copied().unwrap_or(false) || self.ap.sel.as_ref().is_some_and(|s| s[i]),
                    None => m.as_ref().is_some_and(|m| m[i]),
                }
            };
            if inside && !mods.shift && !mods.alt {
                self.ap_move_start(x, y);
                return;
            }
            let op = if mods.shift { 1 } else if mods.alt { 2 } else { 0 };
            if t == ATool::Wand {
                if !self.ap_in(x, y) {
                    return;
                }
                let Some((aa, _)) = self.ap_get(fi, &l) else { return };
                let r = if self.ap.cont {
                    let line = if self.prefs.wand_line {
                        edit::wand_line_mask(&aa, w, h, x as usize, y as usize, self.prefs.wand_ltol)
                    } else {
                        None
                    };
                    line.unwrap_or_else(|| self.ap_flood(&aa, x, y, None))
                } else {
                    self.ap_same_all(&aa, x, y)
                };
                self.ap_sel_combine(r, op);
                return;
            }
            self.ap.flt = None;
            self.ap.drag = Some(ApDrag::Sel { lasso: t == ATool::Lasso, op, a: (x, y), b: (x, y), pts: vec![(pfx, pfy)] });
            return;
        }
        if !self.ap_in(x, y) && !matches!(t, ATool::Line | ATool::Rect | ATool::Grad) {
            return;
        }
        if t == ATool::Swap {
            self.ap_swap(fi, &l, x, y);
            return;
        }
        let Some((aa, p0)) = self.ap_get(fi, &l) else { return };
        self.push_a();
        self.an.playing = false;
        let sm = (t == ATool::Smudge).then(|| {
            Box::new(edit::Smudge::new(aa.clone(), self.prefs.smudge_size, self.prefs.smudge_str, self.prefs.smudge_pal))
        });
        let sig0 = self.ap_sig(fi, &l);
        let s = ApS {
            t,
            fi,
            l,
            a0: aa.clone(),
            a: aa,
            p0,
            m,
            start: (x, y),
            last: (x, y),
            c2: sec,
            fill_rect: mods.shift,
            done: vec![false; w * h],
            rm: vec![false; w * h],
            sm,
            sig0,
        };
        self.ap.flt = None;
        self.ap.drag = Some(ApDrag::Stroke(Box::new(s)));
        self.ap_stroke((x, y), true);
    }

    pub(super) fn ap_move(&mut self, fx: f64, fy: f64, alt: bool) {
        let (pfx, pfy, x, y) = self.ap_pt(fx, fy);
        self.ap.hover = Some((x, y));
        match &mut self.ap.drag {
            Some(ApDrag::Sel { lasso, b, pts, .. }) => {
                if *lasso && pts.last().is_none_or(|q| (q.0 - pfx).abs() + (q.1 - pfy).abs() > 0.2) {
                    pts.push((pfx, pfy));
                }
                *b = (x, y);
            }
            Some(ApDrag::Move { a, dx, dy, .. }) => {
                let (nx, ny) = (x - a.0, y - a.1);
                if (nx, ny) != (*dx, *dy) {
                    *dx = nx;
                    *dy = ny;
                    self.ap_flt_write(nx, ny);
                    if let Some(ApDrag::Move { pushed, .. }) = &mut self.ap.drag {
                        *pushed = true;
                    }
                }
            }
            Some(ApDrag::Stroke(s)) => {
                if s.last != (x, y) || matches!(s.t, ATool::Line | ATool::Rect | ATool::Grad) && s.last != (x, y) {
                    self.ap_stroke((x, y), false);
                }
            }
            Some(ApDrag::Vec { .. }) => self.av_move(pfx, pfy, alt),
            None => {}
        }
    }

    pub(super) fn ap_up(&mut self) {
        let Some(d) = self.ap.drag.take() else { return };
        let (w, h) = (self.doc.w, self.doc.h);
        match d {
            ApDrag::Sel { lasso, op, a, b, pts } => {
                let r = if lasso {
                    (pts.len() > 2).then(|| poly_mask(&pts, w, h))
                } else {
                    let (x0, x1) = (a.0.min(b.0).clamp(0, w as i32 - 1), a.0.max(b.0).clamp(0, w as i32 - 1));
                    let (y0, y1) = (a.1.min(b.1).clamp(0, h as i32 - 1), a.1.max(b.1).clamp(0, h as i32 - 1));
                    let mut r = vec![false; w * h];
                    for y in y0..=y1 {
                        for x in x0..=x1 {
                            r[y as usize * w + x as usize] = true;
                        }
                    }
                    Some(r)
                };
                match r {
                    Some(r) if !(a == b && !lasso && op == 0) => self.ap_sel_combine(r, op),
                    _ => {
                        self.ap.sel = None;
                        self.ap.flt = None;
                    }
                }
            }
            ApDrag::Move { pushed, .. } => {
                if !pushed {
                    self.an.undo.pop();
                }
            }
            ApDrag::Stroke(s) => {
                if s.t == ATool::Reduce {
                    let (b, from, to) = edit::reduce_in(&s.a0, &s.rm, self.prefs.reduce_tol);
                    self.ap_put(s.fi, &s.l, &b, s.p0.as_deref());
                    self.status = if from > 0 { format!("색 {from}개 → {to}개") } else { "색이 있는 칸이 없어요".into() };
                }
                if self.ap_sig(s.fi, &s.l) == s.sig0 {
                    self.an.undo.pop();
                }
            }
            ApDrag::Vec { .. } => {}
        }
    }

    /// 도구별 한 걸음. 직선·사각형·그라데이션은 처음 그림(A0)에서 매번 다시 그려서 끄는 동안 바로 보여요.
    fn ap_stroke(&mut self, p: (i32, i32), first: bool) {
        let Some(ApDrag::Stroke(mut s)) = self.ap.drag.take() else { return };
        let (w, h) = (self.doc.w, self.doc.h);
        let col = if s.t == ATool::Erase {
            [0, 0, 0, 0]
        } else {
            let c = if s.c2 { self.secondary } else { self.primary };
            [c[0], c[1], c[2], 255]
        };
        let from = if first { p } else { s.last };
        let mut put = true;
        match s.t {
            ATool::Pen | ATool::Erase => {
                let m = s.m.clone();
                for (x, y) in ops::line(from.0, from.1, p.0, p.1) {
                    let aa = &mut s.a;
                    self.ap_dab(m.as_deref(), x, y, &mut |i| aa[i] = col);
                }
                s.last = p;
            }
            ATool::Shade => {
                let m = s.m.clone();
                let hs = self.prefs.hs.clone();
                for (x, y) in ops::line(from.0, from.1, p.0, p.1) {
                    let (aa, done) = (&mut s.a, &mut s.done);
                    let dark = !s.c2;
                    self.ap_dab(m.as_deref(), x, y, &mut |i| {
                        if done[i] || aa[i][3] == 0 {
                            return;
                        }
                        done[i] = true;
                        let r = color::ramp_of(aa[i], &hs);
                        let mid = (r.len() - 1) / 2;
                        let k = if dark { mid.saturating_sub(1) } else { (mid + 1).min(r.len() - 1) };
                        let c = r[k];
                        aa[i] = [c[0], c[1], c[2], aa[i][3]];
                    });
                }
                s.last = p;
            }
            ATool::Fill => {
                if !first {
                    put = false;
                } else {
                    let r = self.ap_flood(&s.a, p.0, p.1, s.m.as_deref());
                    for i in 0..w * h {
                        if r[i] && self.pattern.hit((i % w) as i32, (i / w) as i32) {
                            s.a[i] = col;
                        }
                    }
                }
            }
            ATool::Line | ATool::Rect => {
                s.a = s.a0.clone();
                let m = s.m.clone();
                let (a, b) = (s.start, p);
                let pts: Vec<(i32, i32)> = if s.t == ATool::Line && self.prefs.line_iso {
                    ops::iso_line(a.0, a.1, b.0, b.1)
                } else if s.t == ATool::Line {
                    ops::line(a.0, a.1, b.0, b.1)
                } else {
                    ops::rect(a.0, a.1, b.0, b.1, s.fill_rect)
                };
                for (x, y) in pts {
                    let aa = &mut s.a;
                    self.ap_dab(m.as_deref(), x, y, &mut |i| aa[i] = col);
                }
            }
            ATool::Grad => {
                s.a = s.a0.clone();
                if self.ap_in(s.start.0, s.start.1) {
                    let r = s.m.clone().unwrap_or_else(|| self.ap_flood(&s.a0, s.start.0, s.start.1, None));
                    let cols = edit::grad_colors(self.primary, self.secondary, self.prefs.grad_steps.clamp(2, 12));
                    for (i, c) in edit::grad_fill(&r, w, s.start, p, &cols, self.prefs.grad_shape == "rad", self.prefs.grad_dither) {
                        s.a[i] = [c[0], c[1], c[2], 255];
                    }
                }
            }
            ATool::Smudge => {
                let m = s.m.clone();
                let mask = |i: usize| m.as_ref().is_none_or(|m| m[i]);
                if let Some(sm) = &mut s.sm {
                    let pts = if first { vec![p] } else { ops::line(from.0, from.1, p.0, p.1).into_iter().skip(1).collect() };
                    for q in pts {
                        for (i, c) in sm.step(q.0, q.1, first, w, h, &mask) {
                            s.a[i] = c;
                        }
                    }
                }
                s.last = p;
            }
            ATool::Reduce => {
                let sz = self.prefs.reduce_size;
                let o = (sz - 1) / 2;
                let r2 = (sz as f64 / 2.0).powi(2) + 0.01;
                for (x, y) in ops::line(from.0, from.1, p.0, p.1) {
                    for dy in 0..sz {
                        for dx in 0..sz {
                            if sz >= 5 && ((dx - o).pow(2) + (dy - o).pow(2)) as f64 > r2 {
                                continue;
                            }
                            let (xx, yy) = (x - o + dx, y - o + dy);
                            if self.ap_in(xx, yy) {
                                let i = yy as usize * w + xx as usize;
                                if s.m.as_ref().is_none_or(|m| m[i]) {
                                    s.rm[i] = true;
                                }
                            }
                        }
                    }
                }
                s.last = p;
                put = false;
            }
            _ => put = false,
        }
        if put {
            let (fi, l, aa, p0) = (s.fi, s.l.clone(), s.a.clone(), s.p0.clone());
            self.ap_put(fi, &l, &aa, p0.as_deref());
        }
        self.ap.drag = Some(ApDrag::Stroke(s));
    }

    /// 색 바꾸기: 누른 칸 색과 비슷한 색을 주색으로. '모든 장'이면 이 동작의 모든 장에
    fn ap_swap(&mut self, fi: usize, l: &ALayer, x: i32, y: i32) {
        let Some((aa, _)) = self.ap_get(fi, l) else { return };
        let w = self.doc.w;
        let c0 = aa[y as usize * w + x as usize];
        if c0[3] == 0 {
            self.status = "빈 칸이에요. 색이 있는 칸을 눌러요".into();
            return;
        }
        let f3 = |c: Px| [c[0] as f64, c[1] as f64, c[2] as f64];
        let l0 = color::lab64(f3(c0));
        let to = color::lab64(f3(self.primary));
        let tol = self.prefs.swap_tol as f64 / 400.0;
        let keep = self.prefs.swap_keep;
        let cur = self.primary;
        let mut memo: HashMap<u32, Option<Px>> = HashMap::new();
        let mut conv = |c: Px| -> Option<Px> {
            *memo.entry(edit::key(c)).or_insert_with(|| {
                let lc = color::lab64(f3(c));
                let d = ((lc[0] - l0[0]).powi(2) + (lc[1] - l0[1]).powi(2) + (lc[2] - l0[2]).powi(2)).sqrt();
                if d > tol + 1e-9 {
                    return None;
                }
                if keep {
                    let ch = to[1].hypot(to[2]);
                    let hh = to[2].atan2(to[1]);
                    let r = color::lab_fit64((to[0] + (lc[0] - l0[0])).clamp(0.0, 1.0), ch, hh);
                    Some([r[0].round().clamp(0.0, 255.0) as u8, r[1].round().clamp(0.0, 255.0) as u8, r[2].round().clamp(0.0, 255.0) as u8, 255])
                } else {
                    Some([cur[0], cur[1], cur[2], 255])
                }
            })
        };
        let frames: Vec<usize> = if self.ap.sw_all && !l.sh { (0..self.cur_anim().frames.len()).collect() } else { vec![fi] };
        let m = self.ap.sel.clone();
        self.push_a();
        let mut n = 0;
        for f in frames.iter().copied() {
            let Some((mut g, p0)) = self.ap_get(f, l) else { continue };
            for i in 0..g.len() {
                if m.as_ref().is_some_and(|m| !m[i]) || g[i][3] == 0 {
                    continue;
                }
                if let Some(r) = conv(g[i]) {
                    if r[..3] != g[i][..3] {
                        g[i] = [r[0], r[1], r[2], g[i][3]];
                        n += 1;
                    }
                }
            }
            self.ap_put(f, l, &g, p0.as_deref());
        }
        if n == 0 {
            self.an.undo.pop();
            self.status = "바꿀 칸이 없어요".into();
            return;
        }
        self.status = format!("{n}칸 색을 바꿨어요{}", if frames.len() > 1 { format!(" ({}장)", frames.len()) } else { String::new() });
    }

    // ---------- 선택 ----------

    fn ap_sel_combine(&mut self, r: Vec<bool>, op: u8) {
        self.ap.flt = None;
        let new = match (op, self.ap.sel.take()) {
            (0, _) | (_, None) if op != 2 => r,
            (2, None) => return,
            (1, Some(b)) => b.iter().zip(&r).map(|(a, c)| *a || *c).collect(),
            (_, Some(b)) => b.iter().zip(&r).map(|(a, c)| *a && !*c).collect(),
            _ => r,
        };
        self.ap.sel = new.iter().any(|v| *v).then_some(new);
    }

    /// 떠 있는 조각: 고른 칸을 들어 올려(under = 그 칸을 비운 그림) 끄는 만큼 옮겨 찍어요
    fn ap_lift(&mut self) -> bool {
        let fi = self.fi();
        let l = self.ap_layer();
        if let Some(f) = &self.ap.flt {
            if f.fi == fi && f.lid == l.id && f.sig == self.ap_sig(fi, &l) {
                return true;
            }
        }
        let Some(m) = self.ap.sel.clone() else { return false };
        let Some((aa, p0)) = self.ap_get(fi, &l) else { return false };
        let mut under = aa.clone();
        let mut px = vec![[0u8; 4]; aa.len()];
        for i in 0..aa.len() {
            if m[i] {
                px[i] = aa[i];
                under[i] = [0; 4];
            }
        }
        let sig = self.ap_sig(fi, &l);
        self.ap.flt = Some(AFlt { fi, lid: l.id.clone(), under, px, m: m.clone(), p0, ox: 0, oy: 0, sel0: m, sig });
        true
    }

    fn ap_flt_write(&mut self, dx: i32, dy: i32) {
        let (w, h) = (self.doc.w as i32, self.doc.h as i32);
        let l = self.ap_layer();
        let Some(f) = &mut self.ap.flt else { return };
        f.ox = dx;
        f.oy = dy;
        let mut aa = f.under.clone();
        let mut m2 = vec![false; aa.len()];
        let mut s2 = vec![false; aa.len()];
        for i in 0..aa.len() {
            let (x, y) = ((i as i32 % w) + dx, (i as i32 / w) + dy);
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            let j = (y * w + x) as usize;
            if f.sel0[i] {
                s2[j] = true;
            }
            if !f.m[i] {
                continue;
            }
            m2[j] = true;
            if f.px[i][3] != 0 {
                aa[j] = f.px[i];
            }
        }
        let (fi, p0) = (f.fi, f.p0.clone());
        self.ap_put(fi, &l, &aa, p0.as_deref());
        let sig = self.ap_sig(fi, &l);
        if let Some(f) = &mut self.ap.flt {
            f.sig = sig;
        }
        self.ap.sel = Some(s2);
    }

    fn ap_move_start(&mut self, x: i32, y: i32) {
        if !self.ap_lift() {
            return;
        }
        let (ox, oy) = self.ap.flt.as_ref().map_or((0, 0), |f| (f.ox, f.oy));
        self.push_a();
        self.ap.drag = Some(ApDrag::Move { a: (x - ox, y - oy), dx: ox, dy: oy, pushed: false });
    }

    pub(super) fn ap_nudge(&mut self, dx: i32, dy: i32) -> bool {
        if self.ap.sel.is_none() || self.ap_layer().is_vec() || !self.ap_lift() {
            return false;
        }
        let (ox, oy) = self.ap.flt.as_ref().map_or((0, 0), |f| (f.ox, f.oy));
        self.push_a();
        self.ap_flt_write(ox + dx, oy + dy);
        true
    }

    pub(super) fn ap_copy(&mut self, cut: bool) {
        let Some(m) = self.ap.sel.clone() else {
            self.status = "먼저 고를 곳을 선택해요".into();
            return;
        };
        let l = self.ap_layer();
        let Some((aa, _)) = self.ap_get(self.fi(), &l) else { return };
        let w = self.doc.w;
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for (i, v) in m.iter().enumerate() {
            if *v {
                x0 = x0.min(i % w);
                y0 = y0.min(i / w);
                x1 = x1.max(i % w);
                y1 = y1.max(i / w);
            }
        }
        if x0 == usize::MAX {
            return;
        }
        let (cw, ch) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut px = vec![[0u8; 4]; cw * ch];
        for y in 0..ch {
            for x in 0..cw {
                let i = (y0 + y) * w + x0 + x;
                if m[i] {
                    px[y * cw + x] = aa[i];
                }
            }
        }
        self.clip = Some(Floating { w: cw, h: ch, px, x: x0 as i32, y: y0 as i32 });
        if cut {
            self.ap_delete();
        } else {
            self.status = "복사했어요. 다른 장에서 붙이기(Ctrl+V)하면 같은 자리에 들어가요".into();
        }
    }

    fn ap_paste_into(&mut self, fi: usize, l: &ALayer, x0: i32, y0: i32) {
        let Some(c) = self.clip.clone() else { return };
        let Some((mut g, p0)) = self.ap_get(fi, l) else { return };
        let w = self.doc.w;
        for y in 0..c.h {
            for x in 0..c.w {
                let p = c.px[y * c.w + x];
                let (xx, yy) = (x0 + x as i32, y0 + y as i32);
                if p[3] == 0 || !self.ap_in(xx, yy) {
                    continue;
                }
                g[yy as usize * w + xx as usize] = p;
            }
        }
        self.ap_put(fi, l, &g, p0.as_deref());
    }

    pub(super) fn ap_paste(&mut self, all: bool) {
        let Some(c) = self.clip.clone() else {
            self.status = "복사한 조각이 없어요".into();
            return;
        };
        let l = self.ap_layer();
        if l.is_vec() {
            self.status = "벡터 레이어에는 붙일 수 없어요".into();
            return;
        }
        let (w, h) = (self.doc.w, self.doc.h);
        let fits = c.x >= 0 && c.y >= 0 && c.x as usize + c.w <= w && c.y as usize + c.h <= h;
        let (x0, y0) = if fits { (c.x, c.y) } else { ((w.saturating_sub(c.w) / 2) as i32, (h.saturating_sub(c.h) / 2) as i32) };
        if all && !l.sh {
            let n = self.cur_anim().frames.len();
            self.push_a();
            for f in 0..n {
                self.ap_paste_into(f, &l, x0, y0);
            }
            self.status = format!("모든 장({n}장)에 붙였어요");
            return;
        }
        // 지금 장: 붙인 조각을 떠 있는 상태로 둬서 바로 끌어 옮길 수 있어요
        if !self.an.tool.is_sel() {
            self.an.tool = ATool::Sel;
        }
        let fi = self.fi();
        let Some((g, p0)) = self.ap_get(fi, &l) else { return };
        let mut px = vec![[0u8; 4]; w * h];
        let mut m = vec![false; w * h];
        for y in 0..c.h {
            for x in 0..c.w {
                let (xx, yy) = (x0 + x as i32, y0 + y as i32);
                let p = c.px[y * c.w + x];
                if p[3] == 0 || !self.ap_in(xx, yy) {
                    continue;
                }
                let i = yy as usize * w + xx as usize;
                m[i] = true;
                px[i] = p;
            }
        }
        if !m.iter().any(|v| *v) {
            return;
        }
        self.push_a();
        self.ap.sel = Some(m.clone());
        self.ap.flt = Some(AFlt { fi, lid: l.id.clone(), under: g, px, m: m.clone(), p0, ox: 0, oy: 0, sel0: m, sig: String::new() });
        self.ap_flt_write(0, 0);
        self.status = "붙였어요. 끌어서 옮길 수 있어요".into();
    }

    pub(super) fn ap_delete(&mut self) {
        let Some(m) = self.ap.sel.clone() else { return };
        let fi = self.fi();
        let l = self.ap_layer();
        let Some((mut g, p0)) = self.ap_get(fi, &l) else { return };
        self.push_a();
        for i in 0..g.len() {
            if m[i] {
                g[i][3] = 0;
            }
        }
        self.ap_put(fi, &l, &g, p0.as_deref());
        self.ap.flt = None;
    }

    pub(super) fn ap_flip(&mut self, horiz: bool) {
        let Some(m) = self.ap.sel.clone() else { return };
        let (w, h) = (self.doc.w, self.doc.h);
        let fi = self.fi();
        let l = self.ap_layer();
        let Some((g, p0)) = self.ap_get(fi, &l) else { return };
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for (i, v) in m.iter().enumerate() {
            if *v {
                x0 = x0.min(i % w);
                y0 = y0.min(i / w);
                x1 = x1.max(i % w);
                y1 = y1.max(i / w);
            }
        }
        let mut b = g.clone();
        for i in 0..g.len() {
            if m[i] {
                b[i][3] = 0;
            }
        }
        let mut nm = vec![false; w * h];
        for i in 0..g.len() {
            if !m[i] {
                continue;
            }
            let (x, y) = (i % w, i / w);
            let (tx, ty) = if horiz { (x0 + x1 - x, y) } else { (x, y0 + y1 - y) };
            let j = ty * w + tx;
            nm[j] = true;
            b[j] = g[i];
        }
        let _ = h;
        self.push_a();
        self.ap_put(fi, &l, &b, p0.as_deref());
        self.ap.sel = Some(nm);
        self.ap.flt = None;
    }

    pub(super) fn ap_sel_all(&mut self) {
        self.ap.sel = Some(vec![true; self.doc.w * self.doc.h]);
        self.ap.flt = None;
        if !self.an.tool.is_sel() {
            self.an.tool = ATool::Sel;
        }
    }

    pub(super) fn ap_sel_none(&mut self) {
        self.ap.sel = None;
        self.ap.flt = None;
    }

    // ---------- 벡터 레이어(장마다 선) ----------

    fn av_paths(&self, l: &ALayer) -> Vec<VPath> {
        let (w, h) = (self.doc.w, self.doc.h);
        self.ap_data(self.fi(), l).map(|pd| anim::vec_paths(&pd, w, h)).unwrap_or_default()
    }

    fn av_set(&mut self, l: &ALayer, ps: Vec<VPath>) {
        let n = self.doc.w.max(self.doc.h);
        let fi = self.fi();
        let ci = self.an.cur;
        let a = &mut self.doc.anims[ci];
        let pd = (!ps.is_empty()).then(|| CellData { n, d: BTreeMap::new(), paths: Some(ps) });
        if l.sh {
            match pd {
                Some(p) => {
                    a.ly_d.insert(l.id.clone(), p);
                }
                None => {
                    a.ly_d.remove(&l.id);
                }
            }
        } else {
            let fr = &mut a.frames[fi];
            match pd {
                Some(p) => {
                    fr.ly.get_or_insert_with(BTreeMap::new).insert(l.id.clone(), p);
                }
                None => {
                    if let Some(m) = &mut fr.ly {
                        m.remove(&l.id);
                        if m.is_empty() {
                            fr.ly = None;
                        }
                    }
                }
            }
        }
        self.doc.dirty = true;
        self.bump();
    }

    fn av_snap(&self, x: f64, y: f64) -> (f64, f64) {
        if self.prefs.vec_snap {
            (x.floor() + 0.5, y.floor() + 0.5)
        } else {
            ((x * 4.0).round() / 4.0, (y * 4.0).round() / 4.0)
        }
    }

    /// (path, 점, 0 = 점 / 1 = in / 2 = out)
    fn av_hit(&self, ps: &[VPath], x: f64, y: f64) -> Option<(usize, usize, u8)> {
        let r = (9.0 / self.zoom as f64).max(0.6);
        let mut best = None;
        let mut bd = r;
        for (pi, p) in ps.iter().enumerate() {
            for (k, q) in p.pts.iter().enumerate() {
                if self.ap.vsel.is_some_and(|(a, _)| a == pi) {
                    for (part, v) in [(1u8, q.i), (2u8, q.o)] {
                        if v == [0.0, 0.0] {
                            continue;
                        }
                        let d = (q.x + v[0] - x).hypot(q.y + v[1] - y);
                        if d < bd {
                            bd = d;
                            best = Some((pi, k, part));
                        }
                    }
                }
                let d = (q.x - x).hypot(q.y - y);
                if d < bd {
                    bd = d;
                    best = Some((pi, k, 0));
                }
            }
        }
        best
    }

    fn av_press(&mut self, l: &ALayer, x: f64, y: f64, sec: bool, alt: bool) {
        if !l.is_vec() {
            self.status = "벡터 펜은 벡터 레이어에 그려요. '동작 레이어'에서 벡터 레이어를 더해요".into();
            return;
        }
        if sec {
            self.ap.vcur = None;
            return;
        }
        let mut ps = self.av_paths(l);
        if let Some((pi, k, part)) = self.av_hit(&ps, x, y) {
            if part == 0 && self.ap.vcur == Some(pi) && k == 0 && ps[pi].pts.len() > 2 && !ps[pi].closed {
                self.push_a();
                ps[pi].closed = true;
                self.av_set(l, ps);
                self.ap.vcur = None;
                self.status = "선을 닫았어요".into();
                return;
            }
            if part == 0 && alt {
                self.push_a();
                ps[pi].pts[k].i = [0.0, 0.0];
                ps[pi].pts[k].o = [0.0, 0.0];
                self.av_set(l, ps);
                return;
            }
            self.ap.vsel = Some((pi, k));
            let q = ps[pi].pts[k];
            self.ap.drag = Some(ApDrag::Vec { pi, k, part, gx: x - q.x, gy: y - q.y, pushed: false, alt: false });
            return;
        }
        let (sx, sy) = self.av_snap(x, y);
        self.push_a();
        let pi = match self.ap.vcur {
            Some(pi) if pi < ps.len() && !ps[pi].closed => pi,
            _ => {
                ps.push(VPath {
                    id: vector::new_id("p"),
                    col: hexs(self.primary),
                    w: self.prefs.vec_w,
                    closed: false,
                    fill: None,
                    pp: true,
                    pts: vec![],
                    holes: vec![],
                });
                ps.len() - 1
            }
        };
        ps[pi].pts.push(Anchor { x: sx, y: sy, i: [0.0, 0.0], o: [0.0, 0.0] });
        let k = ps[pi].pts.len() - 1;
        self.av_set(l, ps);
        self.ap.vcur = Some(pi);
        self.ap.vsel = Some((pi, k));
        self.ap.drag = Some(ApDrag::Vec { pi, k, part: 3, gx: 0.0, gy: 0.0, pushed: true, alt: false });
    }

    fn av_move(&mut self, x: f64, y: f64, alt: bool) {
        let Some(ApDrag::Vec { pi, k, part, gx, gy, pushed, .. }) = self.ap.drag.as_ref().map(|d| match d {
            ApDrag::Vec { pi, k, part, gx, gy, pushed, alt } => ApDrag::Vec { pi: *pi, k: *k, part: *part, gx: *gx, gy: *gy, pushed: *pushed, alt: *alt },
            _ => ApDrag::Move { a: (0, 0), dx: 0, dy: 0, pushed: false },
        }) else {
            return;
        };
        let l = self.ap_layer();
        let mut ps = self.av_paths(&l);
        let Some(q) = ps.get_mut(pi).and_then(|p| p.pts.get_mut(k)) else { return };
        if part == 0 {
            let (nx, ny) = self.av_snap(x - gx, y - gy);
            if (nx, ny) == (q.x, q.y) {
                return;
            }
            q.x = nx;
            q.y = ny;
        } else {
            let dv = [x - q.x, y - q.y];
            if part == 3 && dv[0].hypot(dv[1]) < 0.3 {
                return;
            }
            if part == 1 {
                q.i = dv;
                if !alt {
                    q.o = [-dv[0], -dv[1]];
                }
            } else {
                q.o = dv;
                if !alt {
                    q.i = [-dv[0], -dv[1]];
                }
            }
        }
        if !pushed {
            self.push_a();
        }
        self.av_set(&l, ps);
        if let Some(ApDrag::Vec { pushed, .. }) = &mut self.ap.drag {
            *pushed = true;
        }
    }

    pub(super) fn av_end(&mut self) -> bool {
        if self.ap.vcur.take().is_none() {
            return false;
        }
        self.status = "선을 끝냈어요".into();
        true
    }

    pub(super) fn av_del_point(&mut self) -> bool {
        let Some((pi, k)) = self.ap.vsel.take() else { return false };
        let l = self.ap_layer();
        let mut ps = self.av_paths(&l);
        if pi >= ps.len() {
            return false;
        }
        self.push_a();
        let kk = k.min(ps[pi].pts.len().saturating_sub(1));
        ps[pi].pts.remove(kk);
        if ps[pi].pts.is_empty() {
            ps.remove(pi);
        }
        self.av_set(&l, ps);
        if self.ap.vcur == Some(pi) {
            self.ap.vcur = None;
        }
        true
    }

    fn av_color(&mut self) {
        let Some((pi, _)) = self.ap.vsel else { return };
        let l = self.ap_layer();
        let mut ps = self.av_paths(&l);
        if let Some(p) = ps.get_mut(pi) {
            self.push_a();
            p.col = hexs(self.primary);
            self.av_set(&l, ps);
        }
    }

    // ---------- 화면 위 표시 ----------

    /// origin = 여백 포함 그림의 화면 왼쪽 위, z = 확대
    pub(super) fn ap_overlay(&self, painter: &egui::Painter, origin: Pos2, z: f32) {
        let Some(c) = &self.an.comp else { return };
        let s = anim::sc(self.doc.w, self.doc.h) as f64;
        let fr = &self.cur_anim().frames[self.fi()];
        let rt = fr.root.unwrap_or([0.0, 0.0]);
        let ox = c.m as f32 + (rt[0] * s + 0.5).floor() as f32;
        let oy = c.m as f32 + (rt[1] * s + 0.5).floor() as f32;
        let pos = |x: f32, y: f32| origin + Vec2::new((ox + x) * z, (oy + y) * z);
        let (w, h) = (self.doc.w, self.doc.h);
        if let Some(ApDrag::Stroke(st)) = &self.ap.drag {
            if st.t == ATool::Reduce {
                for (i, v) in st.rm.iter().enumerate() {
                    if *v {
                        let p = pos((i % w) as f32, (i / w) as f32);
                        painter.rect_filled(Rect::from_min_size(p, Vec2::splat(z)), 0.0, Color32::from_rgba_unmultiplied(255, 92, 168, 115));
                    }
                }
            }
        }
        let show_sel = self.ap.flt.as_ref().is_none_or(|f| f.fi == self.fi());
        if let (Some(m), true) = (&self.ap.sel, show_sel) {
            let mut segs = vec![];
            for i in 0..w * h {
                if !m[i] {
                    continue;
                }
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                let (xi, yi) = (i % w, i / w);
                if yi == 0 || !m[i - w] {
                    segs.push([pos(x, y), pos(x + 1.0, y)]);
                }
                if yi == h - 1 || !m[i + w] {
                    segs.push([pos(x, y + 1.0), pos(x + 1.0, y + 1.0)]);
                }
                if xi == 0 || !m[i - 1] {
                    segs.push([pos(x, y), pos(x, y + 1.0)]);
                }
                if xi == w - 1 || !m[i + 1] {
                    segs.push([pos(x + 1.0, y), pos(x + 1.0, y + 1.0)]);
                }
            }
            for sg in &segs {
                painter.line_segment(*sg, Stroke::new(2.0, Color32::WHITE));
            }
            for sg in &segs {
                painter.extend(egui::Shape::dashed_line(sg, Stroke::new(1.5, Color32::from_rgb(0xd4, 0x14, 0x5a)), 4.0, 4.0));
            }
        }
        if let Some(ApDrag::Sel { lasso, a, b, pts, .. }) = &self.ap.drag {
            let st = Stroke::new(1.5, Color32::from_rgb(0xd4, 0x14, 0x5a));
            if *lasso {
                let ps: Vec<Pos2> = pts.iter().map(|q| pos(q.0 as f32, q.1 as f32)).collect();
                painter.extend(egui::Shape::dashed_line(&ps, st, 4.0, 3.0));
            } else {
                let r = Rect::from_min_max(
                    pos(a.0.min(b.0) as f32, a.1.min(b.1) as f32),
                    pos(a.0.max(b.0) as f32 + 1.0, a.1.max(b.1) as f32 + 1.0),
                );
                painter.rect_stroke(r, 0.0, st, StrokeKind::Middle);
            }
        }
        let l = self.ap_layer();
        if l.is_vec() {
            let on = self.an.tool == ATool::VPen;
            let ps = self.av_paths(&l);
            for (pi, p) in ps.iter().enumerate() {
                let poly = vector::flat(p, &vector::Mat::ident());
                if poly.len() > 1 {
                    let pts: Vec<Pos2> = poly.iter().map(|q| pos(q[0] as f32, q[1] as f32)).collect();
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new(if on { 2.0 } else { 1.0 }, Color32::from_rgba_unmultiplied(212, 20, 90, if on { 217 } else { 90 })),
                    ));
                }
                if !on {
                    continue;
                }
                for (ki, q) in p.pts.iter().enumerate() {
                    let at = pos(q.x as f32, q.y as f32);
                    let sp = self.ap.vsel.is_some_and(|(a, _)| a == pi);
                    if sp {
                        for hv in [q.i, q.o] {
                            if hv == [0.0, 0.0] {
                                continue;
                            }
                            let hp = at + Vec2::new(hv[0] as f32, hv[1] as f32) * z;
                            painter.line_segment([at, hp], Stroke::new(1.0, Color32::from_rgb(27, 15, 23)));
                            painter.circle(hp, 4.0, Color32::WHITE, Stroke::new(1.0, Color32::from_rgb(27, 15, 23)));
                        }
                    }
                    let on2 = sp && self.ap.vsel.is_some_and(|(_, k)| k == ki);
                    let r = if on2 { 5.0 } else { 4.0 };
                    let fill = if on2 {
                        Color32::from_rgb(0xd4, 0x14, 0x5a)
                    } else if self.ap.vcur == Some(pi) && ki == 0 && p.pts.len() > 2 {
                        Color32::from_rgb(0xff, 0xd4, 0x00)
                    } else {
                        Color32::WHITE
                    };
                    let rr = Rect::from_center_size(at, Vec2::splat(2.0 * r));
                    painter.rect_filled(rr, 0.0, fill);
                    painter.rect_stroke(rr, 0.0, Stroke::new(1.5, Color32::from_rgb(27, 15, 23)), StrokeKind::Middle);
                }
            }
        }
        // 붓 크기 미리보기
        if let (Some((x, y)), true) = (self.ap.hover, matches!(self.an.tool, ATool::Pen | ATool::Erase | ATool::Shade)) {
            if self.ap_in(x, y) {
                let mut cells = vec![];
                ops::stamp(x, y, self.brush, self.round, &mut cells);
                for (xx, yy) in cells {
                    painter.rect_stroke(
                        Rect::from_min_size(pos(xx as f32, yy as f32), Vec2::splat(z)),
                        0.0,
                        Stroke::new(1.0, Color32::from_white_alpha(120)),
                        StrokeKind::Inside,
                    );
                }
            }
        }
    }

    // ---------- 도구 줄 ----------

    fn ap_set_tool(&mut self, t: ATool) {
        if t != ATool::VPen {
            self.ap.vcur = None;
        }
        if !t.is_sel() {
            self.ap.flt = None;
        }
        self.an.tool = t;
    }

    /// 왼쪽 도구 상자(그리기 화면과 같은 모양) + 색 칸·스포이드·색 고르기
    pub(super) fn ap_toolbox(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        for row in ATool::ALL.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for &t in row {
                    let key = format!(" ({})", self.atool_key(t).name());
                    if icons::tool_button(ui, t.icon(), t.name(), self.an.tool == t).on_hover_text(format!("{}{key}", t.name())).clicked() {
                        self.ap_set_tool(t);
                    }
                }
            });
        }
        ui.add_space(8.0);
        ui.separator();
        self.color_box(ui);
    }

    /// 지금 도구 옵션(두 번째 줄)
    pub(super) fn ap_opts(&mut self, ui: &mut egui::Ui) {
        let l = self.ap_layer();
        let where_ = if l.id == "char" {
            "이 장의 캐릭터".to_string()
        } else {
            format!("'{}' 레이어{}", l.name, if l.sh { "(모든 장 공통)" } else { "" })
        };
        ui.horizontal_wrapped(|ui| {
            ui.weak(where_);
            ui.separator();
            match self.an.tool {
                ATool::Pen | ATool::Erase | ATool::Shade | ATool::Line | ATool::Rect => {
                    ui.label("붓 크기");
                    for s in [1, 2, 3, 5] {
                        ui.selectable_value(&mut self.brush, s, s.to_string());
                    }
                    ui.checkbox(&mut self.round, "둥글게");
                    egui::ComboBox::from_id_salt("ap-pat").selected_text(self.pattern.name()).show_ui(ui, |ui| {
                        for p in ops::Pattern::ALL {
                            ui.selectable_value(&mut self.pattern, p, p.name());
                        }
                    });
                    ui.checkbox(&mut self.mirror_x, "좌우 대칭");
                    match self.an.tool {
                        ATool::Shade => {
                            ui.weak("왼쪽 버튼 어둡게 · 오른쪽 버튼 밝게");
                        }
                        ATool::Line => self.iso_opt(ui),
                        ATool::Rect => {
                            ui.weak("Shift = 속 채우기");
                        }
                        _ => {}
                    }
                }
                ATool::Fill => {
                    ui.weak("같은 색으로 이어진 곳을 채워요(오른쪽 버튼 = 보조색)");
                }
                ATool::Sel | ATool::Lasso | ATool::Wand => {
                    if self.an.tool == ATool::Wand {
                        ui.checkbox(&mut self.ap.cont, "이어진 곳만");
                        if ui.checkbox(&mut self.prefs.wand_line, "선은 선 전체").changed() {
                            self.prefs.save();
                        }
                    }
                    let has = self.ap.sel.is_some();
                    let clip = self.clip.is_some();
                    if let Some(m) = &self.ap.sel {
                        ui.weak(format!("{}칸 고름", m.iter().filter(|v| **v).count()));
                    }
                    if ui.button("전체").clicked() {
                        self.ap_sel_all();
                    }
                    if ui.add_enabled(has, egui::Button::new("복사")).clicked() {
                        self.ap_copy(false);
                    }
                    if ui.add_enabled(has, egui::Button::new("잘라내기")).clicked() {
                        self.ap_copy(true);
                    }
                    if ui.add_enabled(clip, egui::Button::new("붙이기")).clicked() {
                        self.ap_paste(false);
                    }
                    if ui.add_enabled(clip && !l.sh, egui::Button::new("모든 장에 붙이기")).on_hover_text("Ctrl+Shift+V").clicked() {
                        self.ap_paste(true);
                    }
                    if ui.add_enabled(has, egui::Button::new("지우기")).clicked() {
                        self.ap_delete();
                    }
                    if ui.add_enabled(has, egui::Button::new("좌우 뒤집기")).clicked() {
                        self.ap_flip(true);
                    }
                    if ui.add_enabled(has, egui::Button::new("상하 뒤집기")).clicked() {
                        self.ap_flip(false);
                    }
                    if ui.add_enabled(has, egui::Button::new("선택 풀기")).clicked() {
                        self.ap_sel_none();
                    }
                }
                ATool::Swap => {
                    if !l.sh {
                        ui.checkbox(&mut self.ap.sw_all, "이 동작 모든 장");
                    }
                    let old = self.tool;
                    self.tool = Tool::Swap;
                    self.tool_opts(ui);
                    self.tool = old;
                }
                ATool::Reduce | ATool::Smudge | ATool::Grad => {
                    let old = self.tool;
                    self.tool = match self.an.tool {
                        ATool::Reduce => Tool::Reduce,
                        ATool::Smudge => Tool::Smudge,
                        _ => Tool::Grad,
                    };
                    self.tool_opts(ui);
                    self.tool = old;
                }
                ATool::VPen => {
                    ui.weak("누르면 점, 끌면 곡선. 첫 점을 누르면 닫혀요. Enter = 선 끝내기, Delete = 점 지우기, Alt+점 = 곡선 풀기");
                    if ui.add_enabled(self.ap.vcur.is_some(), egui::Button::new("선 끝내기")).clicked() {
                        self.av_end();
                    }
                    if ui.add_enabled(self.ap.vsel.is_some(), egui::Button::new("색 입히기")).on_hover_text("고른 선에 주색").clicked() {
                        self.av_color();
                    }
                    if ui.add_enabled(self.ap.vsel.is_some(), egui::Button::new("이 점 지우기")).clicked() {
                        self.av_del_point();
                    }
                }
                ATool::Pose | ATool::Pick => {}
            }
        });
    }

    /// 애니메이션 도구의 단축키: 그리기 화면과 같은 키(바꾼 키도 따라가요). 자세 잡기는 V.
    fn atool_key(&self, t: ATool) -> Key {
        match t.twin() {
            Some(d) => self.tool_key(d),
            // 단축키 창에서 V 를 다른 도구에 줬으면 비어 있는 다른 키를 써요
            None => [Key::V, Key::N, Key::F, Key::T, Key::Z]
                .into_iter()
                .find(|k| Tool::ALL.into_iter().all(|d| self.tool_key(d) != *k))
                .unwrap_or(Key::V),
        }
    }

    /// 애니메이션 화면 단축키 중 그리기 도구 몫. 처리했으면 true
    pub(super) fn ap_key(&mut self, key: Key, m: &egui::Modifiers) -> bool {
        if self.an.tool == ATool::VPen && !m.command {
            match key {
                Key::Enter | Key::Escape if self.av_end() => return true,
                Key::Delete | Key::Backspace if self.av_del_point() => return true,
                _ => {}
            }
        }
        if m.command {
            match key {
                Key::C if self.ap.sel.is_some() => self.ap_copy(false),
                Key::X if self.ap.sel.is_some() => self.ap_copy(true),
                Key::V if self.clip.is_some() => self.ap_paste(m.shift),
                Key::A => self.ap_sel_all(),
                _ => return false,
            }
            return true;
        }
        match key {
            Key::Delete | Key::Backspace if self.ap.sel.is_some() => {
                self.ap_delete();
                return true;
            }
            Key::Escape if self.ap.sel.is_some() => {
                self.ap_sel_none();
                return true;
            }
            _ => {}
        }
        let d = match key {
            Key::ArrowLeft => Some((-1, 0)),
            Key::ArrowRight => Some((1, 0)),
            Key::ArrowUp => Some((0, -1)),
            Key::ArrowDown => Some((0, 1)),
            _ => None,
        };
        if let Some((dx, dy)) = d {
            if self.ap.sel.is_some() && self.an.tool.is_sel() {
                return self.ap_nudge(dx, dy);
            }
            return false;
        }
        if !m.alt && !m.shift {
            if let Some(t) = ATool::ALL.into_iter().find(|t| self.atool_key(*t) == key) {
                if t != ATool::VPen {
                    self.ap.vcur = None;
                }
                if !t.is_sel() {
                    self.ap.flt = None;
                }
                self.an.tool = t;
                return true;
            }
        }
        false
    }

    /// 장·레이어가 바뀌면 떠 있는 조각을 내려놔요
    pub(super) fn ap_reset(&mut self) {
        self.ap.flt = None;
        self.ap.vcur = None;
        self.ap.drag = None;
    }
}

/// 올가미 점(그림 좌표, 실수) → 칸 마스크(칸 가운데가 안에 있으면)
fn poly_mask(pts: &[(f64, f64)], w: usize, h: usize) -> Vec<bool> {
    let mut m = vec![false; w * h];
    for y in 0..h {
        let fy = y as f64 + 0.5;
        let mut xs = vec![];
        for k in 0..pts.len() {
            let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
            if (a.1 <= fy) != (b.1 <= fy) {
                xs.push(a.0 + (fy - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pair in xs.chunks(2) {
            if pair.len() < 2 {
                continue;
            }
            for x in 0..w {
                let fx = x as f64 + 0.5;
                if fx >= pair[0] && fx <= pair[1] {
                    m[y * w + x] = true;
                }
            }
        }
    }
    m
}
