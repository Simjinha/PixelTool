//! 벡터 도구 화면(웹 vector.js · vtools.js · vanim.js · dscale.js 도트→벡터)
//! 벡터 펜(P) · 벡터 붓(Y) · 선 고르기(A) · 벡터 도형(O), 레이어 패널의 벡터 칸, 동작 파츠 장 변형.

use super::*;
use crate::vector::{self as vk, Anchor, BoxF, Mat, VPath, VXf};
use crate::anim;
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Clone)]
pub(super) enum VDrag {
    /// part: 0 앵커, 1 in 핸들, 2 out 핸들, 3 새 점(끌면 곡률)
    Pen { pi: usize, k: usize, part: u8, g: [f64; 2], alt: bool, pushed: bool },
    Brush { pts: Vec<[f64; 2]> },
    Box { q0: [f64; 2], q1: [f64; 2] },
    Move { s: Vec<VPath>, ids: Vec<usize>, q0: [f64; 2], d: Option<[f64; 2]>, pushed: bool },
    Scale { h: &'static str, b: BoxF, s: Vec<VPath>, ids: Vec<usize>, pushed: bool },
    Rot { b: BoxF, s: Vec<VPath>, ids: Vec<usize>, q0: [f64; 2], pushed: bool },
    Shape { a: [f64; 2], made: bool, id: String },
}

pub(super) struct VecState {
    /// 지금 긋는 선(벡터 펜)
    cur: Option<usize>,
    /// 고른 점 (선, 점)
    sel: Option<(usize, usize)>,
    /// 선 고르기로 고른 선들
    pick: BTreeSet<usize>,
    d: Option<VDrag>,
    last_tool: Option<Tool>,
    last_layer: usize,
    last_pri: Px,
    last_sec: Px,
    apply_t: f64,
    last_press: Option<(f64, [f64; 2])>,
    pub(super) smooth: bool,
    /// 동작 파츠 패널에서 고른 레이어 id
    va_id: String,
    va_pushed: bool,
}

impl Default for VecState {
    fn default() -> Self {
        Self {
            cur: None,
            sel: None,
            pick: BTreeSet::new(),
            d: None,
            last_tool: None,
            last_layer: usize::MAX,
            last_pri: [0; 4],
            last_sec: [0; 4],
            apply_t: 0.0,
            last_press: None,
            smooth: true,
            va_id: String::new(),
            va_pushed: false,
        }
    }
}

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

const PINK: Color32 = Color32::from_rgb(212, 20, 90);
const INK: Color32 = Color32::from_rgb(27, 15, 23);

impl DotApp {
    fn vdata(&self) -> Option<&vk::VecData> {
        self.doc.layer().vec.as_deref()
    }
    fn vmat(&self) -> Mat {
        let (w, h) = (self.doc.w, self.doc.h);
        self.vdata().map_or(Mat::ident(), |v| Mat::new(&v.paths, &v.xf, None, w, h))
    }
    fn vpaths(&self) -> &[VPath] {
        self.vdata().map_or(&[], |v| &v.paths)
    }
    fn vmut(&mut self, push: bool, label: &str, f: impl FnOnce(&mut Vec<VPath>)) {
        self.doc.vec_mut(push, label, |v| f(&mut v.paths));
        self.used_dirty = true;
        self.pm.cache = None;
    }
    /// 지금 속성을 바꿀 선들: 선 고르기면 고른 선들, 다른 벡터 도구면 고른 선 하나
    fn vt_targets(&self) -> Vec<usize> {
        let n = self.vpaths().len();
        if self.tool == Tool::VSel {
            return self.vt.pick.iter().copied().filter(|&i| i < n).collect();
        }
        match self.vt.sel {
            Some((pi, _)) if pi < n => vec![pi],
            _ => vec![],
        }
    }
    fn vsnap(&self, x: f64, y: f64) -> [f64; 2] {
        vk::snap_pt(x, y, self.prefs.vec_snap)
    }
    fn new_vec_layer(&mut self) {
        self.doc.commit_floating();
        self.doc.checkpoint("벡터 레이어");
        self.doc.add_vec_layer(vec![]);
        self.vt.cur = None;
        self.vt.sel = None;
        self.vt.pick.clear();
        self.vt.last_layer = self.doc.active;
    }

    /// 매 화면: 도구·레이어가 바뀌면 고른 것 풀기, 선 고르기에서 색을 고르면 고른 선 색 바꾸기
    pub(super) fn vec_tick(&mut self) {
        if self.vt.last_tool != Some(self.tool) {
            if self.tool != Tool::VSel {
                self.vt.pick.clear();
            }
            self.vt.d = None;
            self.vt.last_tool = Some(self.tool);
        }
        if self.vt.last_layer != self.doc.active {
            self.vt = VecState { smooth: self.vt.smooth, va_id: std::mem::take(&mut self.vt.va_id), ..Default::default() };
            self.vt.last_tool = Some(self.tool);
            self.vt.last_layer = self.doc.active;
            self.vt.last_pri = self.primary;
            self.vt.last_sec = self.secondary;
        }
        let n = self.vpaths().len();
        self.vt.pick.retain(|&i| i < n);
        if self.vt.cur.is_some_and(|c| c >= n) {
            self.vt.cur = None;
        }
        if self.vt.sel.is_some_and(|(p, _)| p >= n) {
            self.vt.sel = None;
        }
        let (pc, sc) = (self.primary != self.vt.last_pri, self.secondary != self.vt.last_sec);
        self.vt.last_pri = self.primary;
        self.vt.last_sec = self.secondary;
        if (pc || sc) && self.tool == Tool::VSel && self.an.mode == anim_ui::Mode::Draw {
            let ids = self.vt_targets();
            if !ids.is_empty() {
                let push = now() - self.vt.apply_t > 0.7;
                self.vt.apply_t = now();
                let (p, s) = (color::hex(self.primary), color::hex(self.secondary));
                self.vmut(push, "벡터 색", |ps| {
                    for i in ids {
                        if pc {
                            ps[i].col = p.clone();
                        }
                        if sc && ps[i].fill.is_some() {
                            ps[i].fill = Some(s.clone());
                        }
                    }
                });
            }
        }
    }

    // ---------- 누르기 ----------
    pub(super) fn vec_press(&mut self, q: [f64; 2], sec: bool, mods: &egui::Modifiers) {
        self.doc.commit_floating();
        let z = self.zoom as f64;
        // 두 번 누르기(벡터 펜: 선 끝내기)
        let t = now();
        let dbl = self.vt.last_press.is_some_and(|(t0, p0)| t - t0 < 0.4 && (p0[0] - q[0]).hypot(p0[1] - q[1]) * z < 8.0);
        self.vt.last_press = Some((t, q));
        if self.tool == Tool::VSel {
            if !self.doc.layer().is_vec() {
                self.status = "벡터 레이어를 고른 뒤 써요. 벡터 붓(Y)·도형(O)으로 그리면 벡터 레이어가 생겨요".into();
                return;
            }
            let m = self.vmat();
            let ps = self.vpaths().to_vec();
            let ids: Vec<usize> = self.vt.pick.iter().copied().collect();
            let hr = (7.0 / z).max(0.5);
            if let Some(b) = vk::bbox(&ps, &ids, &m) {
                for (k, hp) in vk::handles(&b) {
                    if (hp[0] - q[0]).hypot(hp[1] - q[1]) < hr {
                        self.vt.d = Some(if k == "rot" {
                            VDrag::Rot { b, s: ps, ids, q0: q, pushed: false }
                        } else {
                            VDrag::Scale { h: k, b, s: ps, ids, pushed: false }
                        });
                        return;
                    }
                }
            }
            if let Some(hi) = vk::hit_path(&ps, &m, q, (8.0 / z).max(0.6)) {
                let grp: BTreeSet<usize> = if self.prefs.vt_link && !mods.alt {
                    vk::linked(&ps, &m, hi, 0.75).into_iter().collect()
                } else {
                    BTreeSet::from([hi])
                };
                if mods.shift {
                    if self.vt.pick.contains(&hi) {
                        for i in &grp {
                            self.vt.pick.remove(i);
                        }
                    } else {
                        self.vt.pick.extend(grp);
                    }
                } else if !self.vt.pick.contains(&hi) || mods.alt {
                    self.vt.pick = grp;
                }
                self.vt.sel = Some((hi, 0));
                let ids = self.vt.pick.iter().copied().collect();
                self.vt.d = Some(VDrag::Move { s: ps, ids, q0: q, d: None, pushed: false });
                return;
            }
            if !mods.shift {
                self.vt.pick.clear();
            }
            self.vt.d = Some(VDrag::Box { q0: q, q1: q });
            return;
        }
        if !self.doc.layer().is_vec() {
            self.new_vec_layer();
        }
        match self.tool {
            Tool::VBrush => self.vt.d = Some(VDrag::Brush { pts: vec![q] }),
            Tool::VShape => self.vt.d = Some(VDrag::Shape { a: q, made: false, id: String::new() }),
            Tool::VPen => self.pen_press(q, sec, mods, dbl),
            _ => {}
        }
    }

    fn pen_press(&mut self, q: [f64; 2], sec: bool, mods: &egui::Modifiers, dbl: bool) {
        if sec || (dbl && self.vt.cur.is_some()) {
            if self.vt.cur.take().is_some() {
                self.status = "선을 끝냈어요".into();
            }
            return;
        }
        let m = self.vmat();
        let z = self.zoom as f64;
        let ps = self.vpaths().to_vec();
        // 가까운 앵커·핸들
        let r = (9.0 / z).max(0.45);
        let mut best: Option<(usize, usize, u8)> = None;
        let mut bd = r;
        for (pi, p) in ps.iter().enumerate() {
            for (k, a) in p.pts.iter().enumerate() {
                let aa = m.f(a.x, a.y);
                let mut cand = vec![(0u8, aa)];
                if self.vt.sel.is_some_and(|(s, _)| s == pi) {
                    let (vi, vo) = (m.v(a.i), m.v(a.o));
                    if a.i != [0.0; 2] {
                        cand.push((1, [aa[0] + vi[0], aa[1] + vi[1]]));
                    }
                    if a.o != [0.0; 2] {
                        cand.push((2, [aa[0] + vo[0], aa[1] + vo[1]]));
                    }
                }
                for (part, pp) in cand {
                    let dd = (pp[0] - q[0]).hypot(pp[1] - q[1]) - if part == 0 { 0.0 } else { 0.05 };
                    if dd < bd {
                        bd = dd;
                        best = Some((pi, k, part));
                    }
                }
            }
        }
        if let Some((pi, k, part)) = best {
            let p = &ps[pi];
            if part == 0 && self.vt.cur == Some(pi) && k == 0 && p.pts.len() > 2 && !p.closed {
                self.vmut(true, "선 닫기", |ps| ps[pi].closed = true);
                self.vt.cur = None;
                self.vt.sel = Some((pi, 0));
                self.status = "선을 닫았어요".into();
                return;
            }
            if part == 0 && mods.alt {
                self.vmut(true, "핸들 지우기", |ps| {
                    let a = &mut ps[pi].pts[k];
                    a.i = [0.0; 2];
                    a.o = [0.0; 2];
                });
                self.vt.sel = Some((pi, k));
                return;
            }
            self.vt.sel = Some((pi, k));
            let a = p.pts[k];
            let aa = m.f(a.x, a.y);
            self.vt.d = Some(VDrag::Pen { pi, k, part, g: [q[0] - aa[0], q[1] - aa[1]], alt: mods.alt, pushed: false });
            return;
        }
        let l = m.inv(q[0], q[1]);
        let [x, y] = self.vsnap(l[0], l[1]);
        let cur = self.vt.cur.filter(|&c| ps.get(c).is_some_and(|p| !p.closed));
        let (pi, k) = match cur {
            None => {
                let path = VPath {
                    id: vk::new_id("p"),
                    col: color::hex(self.primary),
                    w: self.prefs.vec_w.max(1),
                    closed: false,
                    fill: None,
                    pp: true,
                    pts: vec![Anchor::at(x, y)],
                    holes: vec![],
                };
                self.vmut(true, "벡터 선", |ps| ps.push(path));
                let pi = self.vpaths().len() - 1;
                self.vt.cur = Some(pi);
                (pi, 0)
            }
            Some(c) => {
                self.vmut(true, "벡터 점", |ps| ps[c].pts.push(Anchor::at(x, y)));
                (c, self.vpaths()[c].pts.len() - 1)
            }
        };
        self.vt.sel = Some((pi, k));
        self.vt.d = Some(VDrag::Pen { pi, k, part: 3, g: [0.0; 2], alt: false, pushed: true });
    }

    // ---------- 끌기·떼기 ----------
    pub(super) fn vec_move(&mut self, q: [f64; 2], down: bool, mods: &egui::Modifiers) {
        let Some(mut d) = self.vt.d.take() else { return };
        if !down {
            self.vec_up(d);
            return;
        }
        let m = self.vmat();
        match &mut d {
            VDrag::Brush { pts } => {
                let t = pts[pts.len() - 1];
                if (q[0] - t[0]).hypot(q[1] - t[1]) >= 0.25 {
                    pts.push(q);
                }
            }
            VDrag::Box { q1, .. } => *q1 = q,
            VDrag::Pen { pi, k, part, g, alt, pushed } => {
                let (pi, k) = (*pi, *k);
                let push = !*pushed;
                if *part == 0 {
                    *pushed = true;
                    let l = m.inv(q[0] - g[0], q[1] - g[1]);
                    let [x, y] = self.vsnap(l[0], l[1]);
                    self.vmut(push, "벡터 점 옮기기", |ps| {
                        let a = &mut ps[pi].pts[k];
                        a.x = x;
                        a.y = y;
                    });
                } else if let Some(a) = self.vpaths().get(pi).and_then(|p| p.pts.get(k)).copied() {
                    let aa = m.f(a.x, a.y);
                    let dv = m.iv([q[0] - aa[0], q[1] - aa[1]]);
                    if *part == 3 && dv[0].hypot(dv[1]) < 0.3 {
                        self.vt.d = Some(d);
                        return;
                    }
                    *pushed = true;
                    let (part, alt, malt) = (*part, *alt, mods.alt);
                    self.vmut(push, "벡터 곡률", |ps| {
                        let b = &mut ps[pi].pts[k];
                        if part == 1 {
                            b.i = dv;
                            if !malt {
                                b.o = [-dv[0], -dv[1]];
                            }
                        } else {
                            b.o = dv;
                            if !malt && !alt {
                                b.i = [-dv[0], -dv[1]];
                            }
                        }
                    });
                }
            }
            VDrag::Move { s, ids, q0, d: dd, pushed } => {
                let (mut dx, mut dy) = (q[0] - q0[0], q[1] - q0[1]);
                if self.prefs.vec_snap {
                    dx = dx.round();
                    dy = dy.round();
                }
                if *dd != Some([dx, dy]) {
                    *dd = Some([dx, dy]);
                    let push = !*pushed;
                    *pushed = true;
                    let (s, ids) = (s.clone(), ids.clone());
                    self.vmut(push, "벡터 옮기기", |ps| vk::xform_paths(ps, &s, &ids, &m, &|a| [a[0] + dx, a[1] + dy]));
                }
            }
            VDrag::Scale { h, b, s, ids, pushed } => {
                let ax = if h.contains('w') { b.x1 } else { b.x0 };
                let ay = if h.starts_with('n') { b.y1 } else { b.y0 };
                let w0 = if h.contains('w') { b.x0 } else { b.x1 } - ax;
                let h0 = if h.starts_with('n') { b.y0 } else { b.y1 } - ay;
                let nz = |v: f64| if v == 0.0 { 1.0 } else { v };
                let (mut sx, mut sy) = ((q[0] - ax) / nz(w0), (q[1] - ay) / nz(h0));
                let sg = |v: f64| if v < 0.0 { -1.0 } else { 1.0 };
                if mods.shift {
                    let k = sx.abs().max(sy.abs());
                    sx = sg(sx) * k;
                    sy = sg(sy) * k;
                }
                if sx.abs() < 0.05 {
                    sx = 0.05 * sg(sx);
                }
                if sy.abs() < 0.05 {
                    sy = 0.05 * sg(sy);
                }
                let push = !*pushed;
                *pushed = true;
                let (s, ids) = (s.clone(), ids.clone());
                self.vmut(push, "벡터 크기", |ps| {
                    vk::xform_paths(ps, &s, &ids, &m, &|a| [ax + (a[0] - ax) * sx, ay + (a[1] - ay) * sy])
                });
            }
            VDrag::Rot { b, s, ids, q0, pushed } => {
                let (cx, cy) = ((b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0);
                let mut a = (q[1] - cy).atan2(q[0] - cx) - (q0[1] - cy).atan2(q0[0] - cx);
                let st = std::f64::consts::PI / 12.0;
                if mods.shift {
                    a = (a / st).round() * st;
                }
                let (c, sn) = (a.cos(), a.sin());
                let push = !*pushed;
                *pushed = true;
                let (s, ids) = (s.clone(), ids.clone());
                self.vmut(push, "벡터 돌리기", |ps| {
                    vk::xform_paths(ps, &s, &ids, &m, &|p| {
                        [cx + (p[0] - cx) * c - (p[1] - cy) * sn, cy + (p[0] - cx) * sn + (p[1] - cy) * c]
                    })
                });
            }
            VDrag::Shape { a, made, id } => {
                let kind = self.prefs.vt_shape;
                let [ax, ay] = *a;
                let (mut bx, mut by) = (q[0], q[1]);
                if mods.shift {
                    if kind == 0 {
                        let st = std::f64::consts::PI / 4.0;
                        let an = ((by - ay).atan2(bx - ax) / st).round() * st;
                        let r = (bx - ax).hypot(by - ay);
                        bx = ax + an.cos() * r;
                        by = ay + an.sin() * r;
                    } else {
                        let s = (bx - ax).abs().max((by - ay).abs());
                        bx = ax + if bx < ax { -s } else { s };
                        by = ay + if by < ay { -s } else { s };
                    }
                }
                let pa = self.vsnap(ax, ay);
                let pb = self.vsnap(bx, by);
                if pa == pb && !*made {
                    self.vt.d = Some(d);
                    return;
                }
                let (pts, closed) = vk::shape_pts(kind, pa, pb, &m);
                if id.is_empty() {
                    *id = vk::new_id("p");
                }
                let fill = closed && self.prefs.vt_fill;
                let w = self.prefs.vec_w;
                let path = VPath {
                    id: id.clone(),
                    col: color::hex(self.primary),
                    w: if fill { w } else { w.max(1) },
                    closed,
                    fill: fill.then(|| color::hex(self.secondary)),
                    pp: true,
                    pts,
                    holes: vec![],
                };
                let was = *made;
                *made = true;
                self.vmut(!was, "벡터 도형", |ps| {
                    if was {
                        *ps.last_mut().unwrap() = path;
                    } else {
                        ps.push(path);
                    }
                });
            }
        }
        self.vt.d = Some(d);
    }

    fn vec_up(&mut self, d: VDrag) {
        match d {
            VDrag::Brush { pts } => self.brush_end(&pts),
            VDrag::Box { q0, q1 } => {
                let (x0, x1, y0, y1) = (q0[0].min(q1[0]), q0[0].max(q1[0]), q0[1].min(q1[1]), q0[1].max(q1[1]));
                if x1 - x0 > 0.3 || y1 - y0 > 0.3 {
                    let m = self.vmat();
                    let ps = self.vpaths().to_vec();
                    let ps = &ps;
                    for i in 0..ps.len() {
                        if let Some(b) = vk::bbox(ps, &[i], &m) {
                            if b.x1 >= x0 && b.x0 <= x1 && b.y1 >= y0 && b.y0 <= y1 {
                                self.vt.pick.insert(i);
                            }
                        }
                    }
                }
                self.vt.sel = self.vt.pick.iter().next_back().map(|&i| (i, 0));
            }
            VDrag::Shape { made: true, .. } => {
                let n = self.vpaths().len() - 1;
                self.vt.pick = BTreeSet::from([n]);
                self.vt.sel = Some((n, 0));
            }
            _ => {}
        }
    }

    fn brush_end(&mut self, raw: &[[f64; 2]]) {
        if raw.is_empty() || !self.doc.layer().is_vec() {
            return;
        }
        let m = self.vmat();
        let loc: Vec<[f64; 2]> = raw.iter().map(|p| m.inv(p[0], p[1])).collect();
        let len: f64 = raw.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
        let (f, l) = (raw[0], raw[raw.len() - 1]);
        let closed = raw.len() > 8 && len > 4.0 && (f[0] - l[0]).hypot(f[1] - l[1]) < 1.5;
        let mut pts = if len < 0.5 { vec![Anchor::at(loc[0][0], loc[0][1])] } else { vk::fit(&loc, closed) };
        if self.prefs.vec_snap {
            for p in &mut pts {
                [p.x, p.y] = self.vsnap(p.x, p.y);
            }
        }
        let fill = closed && self.prefs.vt_fill;
        let path = VPath {
            id: vk::new_id("p"),
            col: color::hex(self.primary),
            w: self.prefs.vec_w.max(1),
            closed,
            fill: fill.then(|| color::hex(self.secondary)),
            pp: true,
            pts,
            holes: vec![],
        };
        self.vmut(true, "벡터 붓", |ps| ps.push(path));
        let n = self.vpaths().len() - 1;
        self.vt.sel = Some((n, 0));
        self.vt.pick = BTreeSet::from([n]);
    }

    // ---------- 키 ----------
    /// 벡터 도구가 쓴 키는 먹어요(다른 단축키로 안 넘어가게)
    pub(super) fn vec_keys(&mut self, ctx: &egui::Context) {
        if !self.tool.is_vec() || ctx.egui_wants_keyboard_input() || !self.doc.layer().is_vec() {
            return;
        }
        let take = |k: Key, m: egui::Modifiers| ctx.input_mut(|i| i.consume_key(m, k));
        let none = egui::Modifiers::NONE;
        let cmd = egui::Modifiers::COMMAND;
        if self.vt.cur.is_some() && (take(Key::Enter, none) || take(Key::Escape, none)) {
            self.vt.cur = None;
            return;
        }
        if self.tool == Tool::VPen {
            if let Some((pi, k)) = self.vt.sel {
                if self.doc.sel.is_none() && (take(Key::Delete, none) || take(Key::Backspace, none)) {
                    self.vmut(true, "벡터 점 지우기", |ps| {
                        ps[pi].pts.remove(k);
                        if ps[pi].pts.is_empty() {
                            ps.remove(pi);
                        }
                    });
                    self.vt.sel = None;
                    if self.vt.cur == Some(pi) && self.vpaths().get(pi).is_none() {
                        self.vt.cur = None;
                    }
                }
            }
            return;
        }
        if self.tool != Tool::VSel {
            return;
        }
        if !self.vt_targets().is_empty() && (take(Key::Delete, none) || take(Key::Backspace, none)) {
            self.vt_delete();
            return;
        }
        if take(Key::A, cmd) {
            self.vt.pick = (0..self.vpaths().len()).collect();
            return;
        }
        if take(Key::D, cmd) {
            self.vt_dup();
            return;
        }
        if !self.vt.pick.is_empty() && take(Key::Escape, none) {
            self.vt.pick.clear();
            return;
        }
        if self.vt.pick.is_empty() {
            return;
        }
        for (k, d) in [(Key::ArrowUp, [0.0, -1.0]), (Key::ArrowDown, [0.0, 1.0]), (Key::ArrowLeft, [-1.0, 0.0]), (Key::ArrowRight, [1.0, 0.0])] {
            if take(k, none) {
                let s = self.vpaths().to_vec();
                let ids: Vec<usize> = self.vt.pick.iter().copied().collect();
                let m = self.vmat();
                self.vmut(true, "벡터 옮기기", |ps| vk::xform_paths(ps, &s, &ids, &m, &|a| [a[0] + d[0], a[1] + d[1]]));
            }
        }
    }

    fn vt_apply(&mut self, label: &str, f: impl Fn(&mut VPath)) -> bool {
        let ids = self.vt_targets();
        if ids.is_empty() || !self.doc.layer().is_vec() {
            return false;
        }
        self.vmut(true, label, |ps| {
            for i in ids {
                f(&mut ps[i]);
            }
        });
        true
    }
    fn vt_delete(&mut self) {
        let mut ids = self.vt_targets();
        ids.sort_unstable_by(|a, b| b.cmp(a));
        if ids.is_empty() {
            return;
        }
        self.vmut(true, "벡터 선 지우기", |ps| {
            for i in ids {
                ps.remove(i);
            }
        });
        self.vt.pick.clear();
        self.vt.sel = None;
        self.vt.cur = None;
    }
    fn vt_dup(&mut self) {
        let mut ids = self.vt_targets();
        ids.sort_unstable();
        if ids.is_empty() {
            return;
        }
        let d = self.vmat().iv([1.0, 1.0]);
        let n0 = self.vpaths().len();
        let k = ids.len();
        self.vmut(true, "벡터 복제", |ps| {
            for i in ids {
                let mut c = ps[i].clone();
                c.id = vk::new_id("p");
                for a in c.pts.iter_mut().chain(c.holes.iter_mut().flatten()) {
                    a.x += d[0];
                    a.y += d[1];
                }
                ps.push(c);
            }
        });
        self.vt.pick = (n0..n0 + k).collect();
    }
    fn vt_order(&mut self, front: bool) {
        let ids = self.vt_targets();
        if ids.is_empty() {
            return;
        }
        let set: BTreeSet<usize> = ids.into_iter().collect();
        let mut moved = vec![];
        self.vmut(true, if front { "맨 앞으로" } else { "맨 뒤로" }, |ps| {
            let a: Vec<VPath> = ps.iter().enumerate().filter(|(i, _)| set.contains(i)).map(|x| x.1.clone()).collect();
            let r: Vec<VPath> = ps.iter().enumerate().filter(|(i, _)| !set.contains(i)).map(|x| x.1.clone()).collect();
            moved = if front { (r.len()..r.len() + a.len()).collect() } else { (0..a.len()).collect() };
            *ps = if front { [r, a].concat() } else { [a, r].concat() };
        });
        self.vt.sel = moved.last().map(|&i| (i, 0));
        self.vt.pick = moved.into_iter().collect();
    }

    // ---------- 옵션 줄 ----------
    pub(super) fn vec_opts(&mut self, ui: &mut egui::Ui) {
        let ids = self.vt_targets();
        let p = ids.first().and_then(|&i| self.vpaths().get(i)).cloned();
        ui.label("두께");
        let cur_w = p.as_ref().map_or(self.prefs.vec_w, |p| p.w);
        for w in 0..=3u8 {
            let lab = if w == 0 { "없음".to_string() } else { w.to_string() };
            if ui.selectable_label(cur_w == w, lab).on_hover_text(if w == 0 { "선 없이 채우기만" } else { "" }).clicked()
                && !self.vt_apply("벡터 두께", |p| {
                    p.w = w;
                    if w == 0 && p.fill.is_none() {
                        p.fill = Some(p.col.clone());
                        p.closed = true;
                    }
                })
            {
                self.prefs.vec_w = w;
                self.prefs.save();
            }
        }
        let mut fill = p.as_ref().map_or(self.prefs.vt_fill, |p| p.fill.is_some());
        if ui.checkbox(&mut fill, "보조색으로 채우기").changed() {
            let c2 = color::hex(self.secondary);
            if !self.vt_apply("벡터 채우기", |p| {
                p.fill = if fill { Some(p.fill.clone().unwrap_or(c2.clone())) } else { None };
                if fill {
                    p.closed = true;
                }
                if !fill && p.w == 0 {
                    p.w = 1;
                }
            }) {
                self.prefs.vt_fill = fill;
                self.prefs.save();
            }
        }
        if let Some(p) = &p {
            let mut cl = p.closed;
            if ui.checkbox(&mut cl, "닫기").changed() {
                self.vt_apply("벡터 닫기", |p| {
                    p.closed = cl;
                    if !cl && p.w == 0 {
                        p.w = 1;
                    }
                });
            }
            let mut pp = p.pp;
            if ui.checkbox(&mut pp, "픽셀 퍼펙트").on_hover_text("ㄱ자로 꺾인 칸을 빼서 1칸 두께 대각선으로").changed() {
                self.vt_apply("벡터 선 설정", |p| p.pp = pp);
            }
        }
        if self.tool == Tool::VShape {
            ui.separator();
            for (k, n) in [(0u8, "직선"), (1, "사각형"), (2, "원")] {
                if ui.selectable_label(self.prefs.vt_shape == k, n).clicked() {
                    self.prefs.vt_shape = k;
                    self.prefs.save();
                }
            }
        }
        if self.tool == Tool::VSel && ui.checkbox(&mut self.prefs.vt_link, "이어진 선도 같이").changed() {
            self.prefs.save();
        }
        if ui.checkbox(&mut self.prefs.vec_snap, "칸 가운데에 맞추기").changed() {
            self.prefs.save();
        }
        ui.separator();
        let has = !ids.is_empty();
        if ui.add_enabled(has, egui::Button::new("주색 적용")).on_hover_text("선 = 주색, 채우기 = 보조색").clicked() {
            let (a, b) = (color::hex(self.primary), color::hex(self.secondary));
            self.vt_apply("벡터 색", |p| {
                p.col = a.clone();
                if p.fill.is_some() {
                    p.fill = Some(b.clone());
                }
            });
        }
        if ui.add_enabled(has, egui::Button::new("복제")).clicked() {
            self.vt_dup();
        }
        if ui.add_enabled(has, egui::Button::new("맨 앞")).clicked() {
            self.vt_order(true);
        }
        if ui.add_enabled(has, egui::Button::new("맨 뒤")).clicked() {
            self.vt_order(false);
        }
        if ui.add_enabled(has, egui::Button::new("지우기")).clicked() {
            self.vt_delete();
        }
        if self.tool == Tool::VPen && self.vt.cur.is_some() && ui.button("선 끝내기").clicked() {
            self.vt.cur = None;
        }
        if has {
            ui.weak(format!("고른 선 {}개", ids.len()));
        }
        let note = match self.tool {
            Tool::VPen if !self.doc.layer().is_vec() => "캔버스를 누르면 벡터 레이어를 새로 만들어 그려요.",
            Tool::VPen if self.vt.cur.is_some() => {
                "누르면 점이 이어져요. 끌면 곡선이 돼요. 첫 점(노란색)을 누르면 닫히고, Enter·두 번 누르기·오른쪽 버튼으로 끝내요."
            }
            Tool::VPen => "빈 곳을 누르면 새 선을 시작해요. 점·핸들을 끌어 고치고, Alt+점은 핸들 지우기, Delete는 점 지우기예요.",
            Tool::VBrush => "끌어서 그으면 매끈한 곡선으로 정리돼요. 처음 자리로 돌아오면 닫혀요.",
            Tool::VSel => {
                "선을 눌러 고르면 이어진 선도 같이 골라져요(Alt+클릭은 그 선만). 끌어 옮기고, 모서리로 크기, 위 손잡이로 회전(Shift는 비율·15°). 빈 곳을 끌면 여러 개, Delete 지우기, Ctrl+D 복제."
            }
            _ => "끌어서 그려요. Shift는 정사각형·정원·45°. 채우기를 켜면 보조색으로 채워요.",
        };
        ui.weak(note);
    }

    // ---------- 화면 위 안내선 ----------
    pub(super) fn vec_overlay(&self, painter: &egui::Painter, origin: Pos2) {
        let z = self.zoom;
        let sp = |q: [f64; 2]| origin + Vec2::new(q[0] as f32, q[1] as f32) * z;
        if let Some(VDrag::Box { q0, q1 }) = &self.vt.d {
            let r = Rect::from_two_pos(sp(*q0), sp(*q1));
            painter.rect_stroke(r, 0.0, Stroke::new(1.5, PINK), StrokeKind::Middle);
        }
        if let Some(VDrag::Brush { pts }) = &self.vt.d {
            painter.add(egui::Shape::line(pts.iter().map(|q| sp(*q)).collect(), Stroke::new(2.0, PINK.gamma_multiply(0.8))));
        }
        let Some(v) = self.vdata() else { return };
        let m = self.vmat();
        let on = matches!(self.tool, Tool::VPen | Tool::VSel);
        for (pi, p) in v.paths.iter().enumerate() {
            let mut poly: Vec<Pos2> = vk::flat(p, &m).into_iter().map(sp).collect();
            if poly.is_empty() {
                continue;
            }
            if p.closed {
                poly.push(poly[0]);
            }
            let st = if on { Stroke::new(2.0, PINK.gamma_multiply(0.85)) } else { Stroke::new(1.0, PINK.gamma_multiply(0.35)) };
            painter.add(egui::Shape::line(poly.clone(), st));
            for hh in &p.holes {
                let mut hp: Vec<Pos2> = vk::flat_pts(hh, true, &m).into_iter().map(sp).collect();
                if let Some(&f) = hp.first() {
                    hp.push(f);
                }
                painter.add(egui::Shape::line(hp, st));
            }
            if self.tool == Tool::VSel && self.vt.pick.contains(&pi) {
                painter.add(egui::Shape::line(poly, Stroke::new(3.0, PINK.gamma_multiply(0.9))));
            }
            if self.tool != Tool::VPen {
                continue;
            }
            let selp = self.vt.sel.is_some_and(|(s, _)| s == pi);
            if !selp && self.vt.cur != Some(pi) {
                continue;
            }
            for (ki, a) in p.pts.iter().enumerate() {
                let aa = m.f(a.x, a.y);
                let c = sp(aa);
                if selp {
                    for hv in [a.i, a.o] {
                        if hv == [0.0; 2] {
                            continue;
                        }
                        let t = m.v(hv);
                        let hp = sp([aa[0] + t[0], aa[1] + t[1]]);
                        painter.line_segment([c, hp], Stroke::new(1.0, INK));
                        painter.circle(hp, 4.0, Color32::WHITE, Stroke::new(1.0, INK));
                    }
                }
                let is_sel = self.vt.sel == Some((pi, ki));
                let s = if is_sel { 5.0 } else { 4.0 };
                let fill = if is_sel {
                    PINK
                } else if self.vt.cur == Some(pi) && ki == 0 && p.pts.len() > 2 {
                    Color32::from_rgb(255, 212, 0)
                } else {
                    Color32::WHITE
                };
                let r = Rect::from_center_size(c, Vec2::splat(2.0 * s));
                painter.rect_filled(r, 0.0, fill);
                painter.rect_stroke(r, 0.0, Stroke::new(1.5, INK), StrokeKind::Middle);
            }
        }
        if self.tool == Tool::VSel {
            let ids: Vec<usize> = self.vt.pick.iter().copied().collect();
            if let Some(b) = vk::bbox(&v.paths, &ids, &m) {
                let r = Rect::from_two_pos(sp([b.x0, b.y0]), sp([b.x1, b.y1]));
                painter.rect_stroke(r, 0.0, Stroke::new(1.5, INK), StrokeKind::Middle);
                let hs = vk::handles(&b);
                painter.line_segment([sp([(b.x0 + b.x1) / 2.0, b.y0]), sp(hs[4].1)], Stroke::new(1.5, INK));
                for (k, hp) in hs {
                    let c = sp(hp);
                    if k == "rot" {
                        painter.circle(c, 5.0, PINK, Stroke::new(1.5, INK));
                    } else {
                        let r = Rect::from_center_size(c, Vec2::splat(10.0));
                        painter.rect_filled(r, 0.0, Color32::WHITE);
                        painter.rect_stroke(r, 0.0, Stroke::new(1.5, INK), StrokeKind::Middle);
                    }
                }
            }
        }
    }

    // ---------- 레이어 패널: 벡터 칸 ----------
    pub(super) fn vec_layer_panel(&mut self, ui: &mut egui::Ui) {
        let Some(v) = self.vdata().cloned() else { return };
        ui.separator();
        ui.strong("벡터 레이어");
        ui.weak(format!("선 {}개 · 크기·회전을 바꿔도 도트가 깨지지 않아요", v.paths.len()));
        let mut x = v.xf;
        let n = self.doc.w.max(self.doc.h) as f64;
        let mut ch = false;
        let mut done = false;
        for (val, lo, hi, step, txt) in [
            (&mut x.rot, -180.0, 180.0, 1.0, "회전°"),
            (&mut x.s, 25.0, 400.0, 5.0, "크기%"),
            (&mut x.tx, -n, n, 1.0, "가로 칸"),
            (&mut x.ty, -n, n, 1.0, "세로 칸"),
        ] {
            let r = ui.add(egui::Slider::new(val, lo..=hi).step_by(step).text(txt));
            ch |= r.changed();
            done |= r.drag_stopped();
            if r.double_clicked() {
                *val = if txt.starts_with("크기") { 100.0 } else { 0.0 };
                ch = true;
            }
        }
        if ch {
            self.doc.checkpoint_merged("벡터 변형");
            let li = self.doc.active;
            if let Some(vv) = self.doc.layers[li].vec.as_mut() {
                Arc::make_mut(vv).xf = x;
            }
            self.doc.vec_sync(li);
            self.used_dirty = true;
        }
        let _ = done;
        ui.horizontal(|ui| {
            if ui.button("변형 처음대로").clicked() {
                self.doc.vec_mut(true, "벡터 변형", |v| v.xf = VXf::default());
            }
            if ui.button("픽셀로 굽기").on_hover_text("보통 레이어로 바꿔요. 되돌리기로 벡터로 돌아갈 수 있어요").clicked() {
                self.doc.vec_bake();
                self.status = "픽셀 레이어로 바꿨어요".into();
            }
        });
        // 동작 파츠
        let mut on = v.vanim;
        if ui
            .checkbox(&mut on, "동작 파츠")
            .on_hover_text("골격 부위 나누기에서 빠지고, 동작에서 장마다 따로 돌리고 옮길 수 있어요")
            .changed()
        {
            self.doc.vec_mut(true, "동작 파츠", |v| v.vanim = on);
            self.status = if on { "동작 화면에서 장마다 따로 돌리고 옮길 수 있어요" } else { "동작 파츠를 껐어요" }.into();
        }
        if v.vanim {
            ui.horizontal(|ui| {
                ui.label("따라갈 부위");
                let cur = if v.vpart.is_empty() { "없음".to_string() } else { anim::pname(&v.vpart).to_string() };
                let mut part = v.vpart.clone();
                egui::ComboBox::from_id_salt("vpart").selected_text(cur).show_ui(ui, |ui| {
                    ui.selectable_value(&mut part, String::new(), "없음");
                    for p in anim::PARTS {
                        ui.selectable_value(&mut part, p.to_string(), anim::pname(p));
                    }
                });
                if part != v.vpart {
                    self.doc.vec_mut(true, "동작 파츠", |v| v.vpart = part);
                }
            });
            ui.horizontal(|ui| {
                let mut back = v.vz == "back";
                if ui.selectable_label(!back, "그림 앞").clicked() {
                    back = false;
                }
                if ui.selectable_label(back, "그림 뒤").clicked() {
                    back = true;
                }
                if back != (v.vz == "back") {
                    self.doc.vec_mut(true, "동작 파츠", |v| v.vz = if back { "back".into() } else { "front".into() });
                }
            });
        }
    }

    /// 레이어 패널 버튼들: 새 벡터 레이어, 도트 → 벡터
    pub(super) fn vec_layer_buttons(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("＋ 벡터 레이어").clicked() {
                self.new_vec_layer();
                if !self.tool.is_vec() {
                    self.tool = Tool::VPen;
                }
                self.status = "벡터 레이어를 만들었어요. 캔버스를 눌러 점을 찍어요".into();
            }
            if !self.doc.layer().is_vec() && self.doc.layer().role != doc::Role::Outline {
                if ui
                    .button("도트 → 벡터")
                    .on_hover_text("지금 레이어(선택 영역이 있으면 그 안)의 칸을 같은 색 덩어리마다 벡터 모양으로 바꿔요")
                    .clicked()
                {
                    self.vec_from_px(self.vt.smooth);
                }
                ui.checkbox(&mut self.vt.smooth, "매끈하게");
            }
        });
    }

    pub(super) fn vec_from_px(&mut self, smooth: bool) {
        if self.doc.layer().is_vec() {
            self.status = "이미 벡터 레이어예요".into();
            return;
        }
        self.doc.commit_floating();
        let (w, h) = (self.doc.w, self.doc.h);
        let li = self.doc.active;
        let a = self.doc.layers[li].px.clone();
        let m = self.doc.sel_mask();
        let ps = vk::trace(&a, m.as_deref(), w, h, smooth);
        if ps.is_empty() {
            self.status = "벡터로 바꿀 칸이 없어요".into();
            return;
        }
        let n = ps.len();
        self.doc.checkpoint("도트 → 벡터");
        let mut b = (*a).clone();
        for i in 0..w * h {
            if m.as_ref().is_none_or(|m| m[i]) && b[i][3] >= 128 {
                b[i] = [0; 4];
            }
        }
        self.doc.write_layer(li, b);
        self.doc.add_vec_layer(ps);
        self.doc.sel = None;
        self.vt.cur = None;
        self.vt.sel = None;
        self.used_dirty = true;
        self.status = format!("벡터 선 {n}개로 바꿨어요. 레이어 패널에서 크기·회전을 바꿔도 도트가 깨지지 않아요");
    }

    // ---------- 동작 화면: 벡터 파츠 장 변형 ----------
    pub(super) fn vanim_panel(&mut self, ui: &mut egui::Ui) {
        let ls: Vec<(String, String)> = self
            .doc
            .layers
            .iter()
            .filter(|l| l.is_vanim())
            .map(|l| (l.vec.as_ref().unwrap().id.clone(), l.name.clone()))
            .collect();
        if ls.is_empty() {
            return;
        }
        egui::CollapsingHeader::new("벡터 파츠").default_open(true).show(ui, |ui| {
            if !ls.iter().any(|l| l.0 == self.vt.va_id) {
                self.vt.va_id = ls[0].0.clone();
            }
            let name = ls.iter().find(|l| l.0 == self.vt.va_id).map(|l| l.1.clone()).unwrap_or_default();
            egui::ComboBox::from_id_salt("va_l").selected_text(name).show_ui(ui, |ui| {
                for (id, n) in &ls {
                    ui.selectable_value(&mut self.vt.va_id, id.clone(), n);
                }
            });
            let id = self.vt.va_id.clone();
            let ai = self.an.cur.min(self.doc.anims.len() - 1);
            let nf = self.doc.anims[ai].frames.len().max(1);
            let fi = self.an.fi % nf;
            let v = self.doc.anims[ai].frames[fi].vx.as_ref().and_then(|m| m.get(&id)).copied().unwrap_or_default();
            let n = self.doc.w.max(self.doc.h) as f64;
            let mut nv = v;
            let mut ch = false;
            let mut end = false;
            for (val, lo, hi, st, txt, d0) in [
                (&mut nv.rot, -180.0, 180.0, 1.0, "회전°", 0.0),
                (&mut nv.s, 25.0, 300.0, 5.0, "크기%", 100.0),
                (&mut nv.tx, -n, n, 0.5, "가로 칸", 0.0),
                (&mut nv.ty, -n, n, 0.5, "세로 칸", 0.0),
            ] {
                let r = ui.add(egui::Slider::new(val, lo..=hi).step_by(st).text(txt));
                ch |= r.changed();
                end |= r.drag_stopped() || (r.changed() && !r.dragged());
                if r.double_clicked() {
                    *val = d0;
                    ch = true;
                    end = true;
                }
            }
            if ch {
                if !self.vt.va_pushed {
                    self.push_a();
                    self.vt.va_pushed = true;
                }
                self.an.playing = false;
                let a = &mut self.doc.anims[ai];
                let mut nv2 = nv;
                nv2.auto = false;
                a.frames[fi].vx.get_or_insert_with(Default::default).insert(id.clone(), nv2);
                let mut vx: Vec<_> = a.frames.iter().map(|f| f.vx.clone()).collect();
                vk::interp(&mut vx, &id);
                for (f, v) in a.frames.iter_mut().zip(vx) {
                    f.vx = v;
                }
                self.bump();
            }
            if end {
                self.vt.va_pushed = false;
            }
            let a = &self.doc.anims[ai];
            let keys: Vec<usize> = a
                .frames
                .iter()
                .enumerate()
                .filter(|(_, f)| f.vx.as_ref().and_then(|m| m.get(&id)).is_some_and(|v| !v.auto))
                .map(|(i, _)| i + 1)
                .collect();
            let is_key = keys.contains(&(fi + 1));
            if keys.is_empty() {
                ui.weak("아직 키가 없어요. 값을 바꾸면 이 장이 키가 되고, 키 사이 장은 자동으로 채워져요.");
            } else {
                ui.weak(format!(
                    "키 장: {}번 · 지금 {}번 장은 {}",
                    keys.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(", "),
                    fi + 1,
                    if is_key { "키예요" } else { "자동으로 채운 장이에요" }
                ));
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(is_key, egui::Button::new("이 장 키 지우기")).clicked() {
                    self.push_a();
                    let a = &mut self.doc.anims[ai];
                    if let Some(m) = a.frames[fi].vx.as_mut() {
                        m.remove(&id);
                    }
                    let mut vx: Vec<_> = a.frames.iter().map(|f| f.vx.clone()).collect();
                    vk::interp(&mut vx, &id);
                    for (f, v) in a.frames.iter_mut().zip(vx) {
                        f.vx = v;
                    }
                    self.bump();
                }
                if ui.add_enabled(!keys.is_empty(), egui::Button::new("키 모두 지우기")).clicked() {
                    self.push_a();
                    for f in &mut self.doc.anims[ai].frames {
                        if let Some(m) = f.vx.as_mut() {
                            m.remove(&id);
                            if m.is_empty() {
                                f.vx = None;
                            }
                        }
                    }
                    self.bump();
                    self.status = "이 동작의 벡터 파츠 키를 모두 지웠어요".into();
                }
            });
        });
    }

    /// 동작 레이어 칸: 벡터 레이어면 픽셀로 굽기, 칸 레이어면 도트 → 벡터(이 장)
    pub(super) fn vec_alayer_ui(&mut self, ui: &mut egui::Ui) {
        let lid = self.an.ly.clone();
        let Some(l) = self.cur_anim().layers().into_iter().find(|l| l.id == lid) else { return };
        if l.id == "char" {
            return;
        }
        let (w, h) = (self.doc.w, self.doc.h);
        let n = w.max(h);
        if l.is_vec() {
            ui.horizontal(|ui| {
                ui.weak("벡터 레이어");
                if ui.button("픽셀로 굽기").clicked() {
                    self.edit_a(|me| {
                        let ci = me.an.cur;
                        let a = &mut me.doc.anims[ci];
                        let conv = |pd: &mut anim::CellData| {
                            if pd.paths.is_none() {
                                return;
                            }
                            let d = anim::vec_cells(pd, w, h)
                                .into_iter()
                                .map(|(i, c)| (format!("{},{}", i % w, i / w), color::hex(c)))
                                .collect();
                            *pd = anim::CellData { n, d, paths: None };
                        };
                        if let Some(pd) = a.ly_d.get_mut(&lid) {
                            conv(pd);
                        }
                        for f in &mut a.frames {
                            if let Some(pd) = f.ly.as_mut().and_then(|m| m.get_mut(&lid)) {
                                conv(pd);
                            }
                        }
                        for x in &mut a.layers {
                            if x.id == lid {
                                x.extra.remove("kind");
                            }
                        }
                    });
                    self.status = "픽셀 레이어로 바꿨어요".into();
                }
            });
            return;
        }
        if ui.button("도트 → 벡터 (이 장)").on_hover_text("이 레이어의 이 장 칸을 벡터 모양으로 바꿔 새 벡터 레이어로 넣어요").clicked() {
            let fi = self.fi();
            let a = self.cur_anim();
            let pd = if l.sh { a.ly_d.get(&lid) } else { a.frames[fi].ly.as_ref().and_then(|m| m.get(&lid)) };
            let mut buf = vec![[0u8; 4]; w * h];
            if let Some(pd) = pd {
                for (i, c) in anim::scale_cells(pd, w, h, false) {
                    if let Some(c) = c {
                        buf[i] = c;
                    }
                }
            }
            let ps = vk::trace(&buf, None, w, h, self.vt.smooth);
            if ps.is_empty() {
                self.status = "벡터로 바꿀 칸이 없어요".into();
                return;
            }
            let cnt = ps.len();
            self.edit_a(|me| {
                let ci = me.an.cur;
                let a = &mut me.doc.anims[ci];
                if a.layers.is_empty() {
                    a.layers = vec![anim::ALayer::char()];
                }
                if l.sh {
                    a.ly_d.remove(&lid);
                } else if let Some(m) = a.frames[fi].ly.as_mut() {
                    m.remove(&lid);
                }
                let mut k = 1;
                while a.layers.iter().any(|x| x.id == format!("v{k}")) {
                    k += 1;
                }
                let id = format!("v{k}");
                let mut nl = anim::ALayer::char();
                nl.id = id.clone();
                nl.name = format!("벡터 {k}");
                nl.extra.insert("kind".into(), serde_json::Value::String("vector".into()));
                let at = a.layers.iter().position(|x| x.id == lid).map_or(a.layers.len(), |p| p + 1);
                a.layers.insert(at, nl);
                a.frames[fi]
                    .ly
                    .get_or_insert_with(Default::default)
                    .insert(id.clone(), anim::CellData { n, d: Default::default(), paths: Some(ps) });
                me.an.ly = id;
            });
            self.status = format!("벡터 선 {cnt}개로 바꿨어요(이 장)");
        }
        ui.checkbox(&mut self.vt.smooth, "매끈하게");
    }
}
