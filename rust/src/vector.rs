//! 벡터 픽셀 드로잉(웹 vector.js · vtools.js · vanim.js · dscale.js 도트→벡터 이식)
//! 좌표는 칸 단위 실수(칸 가운데 = .5). in/out = 앵커 기준 베지어 핸들.
//! 레이어 px 는 래스터 결과(캐시)라서 합성·내보내기·모디파이어는 보통 레이어처럼 그대로 써요.

use crate::color::{hex, unhex, Px};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    #[serde(rename = "in", default)]
    pub i: [f64; 2],
    #[serde(rename = "out", default)]
    pub o: [f64; 2],
}
impl Anchor {
    pub fn at(x: f64, y: f64) -> Self {
        Self { x, y, i: [0.0; 2], o: [0.0; 2] }
    }
}

fn def_w() -> u8 {
    1
}
fn def_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VPath {
    #[serde(default)]
    pub id: String,
    pub col: String,
    /// 0 = 선 없이 채우기만, 1..3
    #[serde(default = "def_w")]
    pub w: u8,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub fill: Option<String>,
    /// 픽셀 퍼펙트
    #[serde(default = "def_true")]
    pub pp: bool,
    pub pts: Vec<Anchor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Anchor>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct VXf {
    #[serde(default)]
    pub tx: f64,
    #[serde(default)]
    pub ty: f64,
    #[serde(default)]
    pub rot: f64,
    /// 크기 %
    #[serde(default = "hundred")]
    pub s: f64,
    /// 동작 장: 키 사이를 자동으로 채운 값
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
}
fn hundred() -> f64 {
    100.0
}
impl Default for VXf {
    fn default() -> Self {
        Self { tx: 0.0, ty: 0.0, rot: 0.0, s: 100.0, auto: false }
    }
}

/// 벡터 레이어 데이터
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VecData {
    /// 동작 장 변형(fr.vx)에서 쓰는 이름
    #[serde(default)]
    pub id: String,
    pub paths: Vec<VPath>,
    #[serde(default)]
    pub xf: VXf,
    /// 동작 파츠: 골격 부위 나누기에서 빠지고 장마다 따로 움직여요
    #[serde(default)]
    pub vanim: bool,
    #[serde(default)]
    pub vpart: String,
    /// "back" = 그림 뒤(빈 칸)에만
    #[serde(default)]
    pub vz: String,
}

pub fn new_id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    format!("{prefix}{:x}{}", t, N.fetch_add(1, Ordering::Relaxed))
}

// ---------- 변형 ----------

pub fn pivot(paths: &[VPath], w: usize, h: usize) -> [f64; 2] {
    let (mut x0, mut y0, mut x1, mut y1) = (1e9f64, 1e9f64, -1e9f64, -1e9f64);
    for p in paths {
        for a in &p.pts {
            x0 = x0.min(a.x);
            x1 = x1.max(a.x);
            y0 = y0.min(a.y);
            y1 = y1.max(a.y);
        }
    }
    if x1 < x0 {
        [w.max(h) as f64 / 2.0; 2]
    } else {
        [(x0 + x1) / 2.0, (y0 + y1) / 2.0]
    }
}

/// 레이어 변형 xf + (동작 장의) 추가 변형 ex. 회전은 시계 방향 +, 크기는 %.
#[derive(Clone, Copy)]
pub struct Mat {
    px: f64,
    py: f64,
    c: f64,
    s: f64,
    tx: f64,
    ty: f64,
    det: f64,
}
impl Mat {
    pub fn ident() -> Self {
        Self { px: 0.0, py: 0.0, c: 1.0, s: 0.0, tx: 0.0, ty: 0.0, det: 1.0 }
    }
    pub fn new(paths: &[VPath], xf: &VXf, ex: Option<&VXf>, w: usize, h: usize) -> Self {
        let e = ex.copied().unwrap_or_default();
        let [px, py] = pivot(paths, w, h);
        let th = (xf.rot + e.rot) * std::f64::consts::PI / 180.0;
        let k = xf.s / 100.0 * (e.s / 100.0);
        let (c, s) = (th.cos() * k, th.sin() * k);
        let det = c * c + s * s;
        Self {
            px,
            py,
            c,
            s,
            tx: xf.tx + e.tx,
            ty: xf.ty + e.ty,
            det: if det == 0.0 { 1.0 } else { det },
        }
    }
    pub fn f(&self, x: f64, y: f64) -> [f64; 2] {
        [
            self.px + self.c * (x - self.px) - self.s * (y - self.py) + self.tx,
            self.py + self.s * (x - self.px) + self.c * (y - self.py) + self.ty,
        ]
    }
    pub fn v(&self, d: [f64; 2]) -> [f64; 2] {
        [self.c * d[0] - self.s * d[1], self.s * d[0] + self.c * d[1]]
    }
    pub fn inv(&self, x: f64, y: f64) -> [f64; 2] {
        let u = x - self.tx - self.px;
        let w = y - self.ty - self.py;
        [self.px + (self.c * u + self.s * w) / self.det, self.py + (-self.s * u + self.c * w) / self.det]
    }
    pub fn iv(&self, d: [f64; 2]) -> [f64; 2] {
        [(self.c * d[0] + self.s * d[1]) / self.det, (-self.s * d[0] + self.c * d[1]) / self.det]
    }
}

/// 앵커들 → 펼친 점들(베지어를 0.25칸 이하 간격으로)
pub fn flat_pts(pts: &[Anchor], closed: bool, m: &Mat) -> Vec<[f64; 2]> {
    let t: Vec<([f64; 2], [f64; 2], [f64; 2])> = pts.iter().map(|a| (m.f(a.x, a.y), m.v(a.i), m.v(a.o))).collect();
    if t.is_empty() {
        return vec![];
    }
    let mut out = vec![t[0].0];
    let seg = |out: &mut Vec<[f64; 2]>, a: &([f64; 2], [f64; 2], [f64; 2]), b: &([f64; 2], [f64; 2], [f64; 2])| {
        let p0 = a.0;
        let p1 = [a.0[0] + a.2[0], a.0[1] + a.2[1]];
        let p2 = [b.0[0] + b.1[0], b.0[1] + b.1[1]];
        let p3 = b.0;
        let len = (p1[0] - p0[0]).hypot(p1[1] - p0[1]) + (p2[0] - p1[0]).hypot(p2[1] - p1[1]) + (p3[0] - p2[0]).hypot(p3[1] - p2[1]);
        let n = ((len * 4.0).ceil() as usize).max(1);
        for k in 1..=n {
            let t = k as f64 / n as f64;
            let u = 1.0 - t;
            let f = |i: usize| u * u * u * p0[i] + 3.0 * u * u * t * p1[i] + 3.0 * u * t * t * p2[i] + t * t * t * p3[i];
            out.push([f(0), f(1)]);
        }
    };
    for k in 0..t.len() - 1 {
        seg(&mut out, &t[k], &t[k + 1]);
    }
    if closed && t.len() > 2 {
        seg(&mut out, &t[t.len() - 1], &t[0]);
    }
    out
}
pub fn flat(p: &VPath, m: &Mat) -> Vec<[f64; 2]> {
    flat_pts(&p.pts, p.closed, m)
}

/// 픽셀 퍼펙트: ㄱ자로 꺾인 가운데 칸을 빼요
fn perfect(c: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    let mut r: Vec<(i32, i32)> = vec![];
    for q in c {
        if r.len() >= 2 {
            let a = r[r.len() - 2];
            let b = r[r.len() - 1];
            if (a.0 == b.0 || a.1 == b.1) && (q.0 == b.0 || q.1 == b.1) && a.0 != q.0 && a.1 != q.1 {
                r.pop();
            }
        }
        r.push(q);
    }
    r
}

pub fn inside(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut ins = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            ins = !ins;
        }
        j = i;
    }
    ins
}

/// 선들 → 칸 지도(w×h). m 은 화면(칸) 좌표로 옮기는 변형.
pub fn raster_paths(paths: &[VPath], m: &Mat, w: usize, h: usize) -> BTreeMap<usize, Px> {
    let mut d = BTreeMap::new();
    let (wi, hi) = (w as i32, h as i32);
    let mut set = |x: i32, y: i32, c: Px| {
        if x >= 0 && y >= 0 && x < wi && y < hi {
            d.insert((y * wi + x) as usize, c);
        }
    };
    for p in paths {
        if p.pts.is_empty() {
            continue;
        }
        let col = unhex(&p.col).unwrap_or([0, 0, 0, 255]);
        let poly = flat(p, m);
        if p.closed && poly.len() > 2 {
            if let Some(fc) = p.fill.as_deref().and_then(unhex) {
                let mut rings = vec![poly.clone()];
                for hh in &p.holes {
                    let r = flat_pts(hh, true, m);
                    if r.len() > 2 {
                        rings.push(r);
                    }
                }
                let (mut x0, mut y0, mut x1, mut y1) = (w as f64, h as f64, 0f64, 0f64);
                for q in &poly {
                    x0 = x0.min(q[0]);
                    x1 = x1.max(q[0]);
                    y0 = y0.min(q[1]);
                    y1 = y1.max(q[1]);
                }
                let ys = (y0.floor() as i32).max(0);
                let ye = (y1.ceil() as i32).min(hi - 1);
                let xs = (x0.floor() as i32).max(0);
                let xe = (x1.ceil() as i32).min(wi - 1);
                for y in ys..=ye {
                    for x in xs..=xe {
                        let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
                        let mut ins = false;
                        for rg in &rings {
                            if inside(rg, cx, cy) {
                                ins = !ins;
                            }
                        }
                        if ins {
                            set(x, y, fc);
                        }
                    }
                }
            }
        }
        if p.w == 0 {
            continue;
        }
        let mut cells: Vec<(i32, i32)> = vec![];
        for q in &poly {
            let (x, y) = (q[0].floor() as i32, q[1].floor() as i32);
            if let Some(&t) = cells.last() {
                if t == (x, y) {
                    continue;
                }
                if (t.0 - x).abs().max((t.1 - y).abs()) > 1 {
                    let (mut cx, mut cy) = t;
                    let dx = (x - cx).abs();
                    let dy = -(y - cy).abs();
                    let sx = if cx < x { 1 } else { -1 };
                    let sy = if cy < y { 1 } else { -1 };
                    let mut er = dx + dy;
                    while cx != x || cy != y {
                        let e2 = 2 * er;
                        if e2 >= dy {
                            er += dy;
                            cx += sx;
                        }
                        if e2 <= dx {
                            er += dx;
                            cy += sy;
                        }
                        cells.push((cx, cy));
                    }
                    continue;
                }
            }
            cells.push((x, y));
        }
        if p.pp {
            cells = perfect(cells);
        }
        let wd = p.w.clamp(1, 3);
        let o: &[i32] = match wd {
            3 => &[-1, 0, 1],
            2 => &[0, 1],
            _ => &[0],
        };
        for (x, y) in cells {
            for &dy in o {
                for &dx in o {
                    if wd == 3 && dx != 0 && dy != 0 {
                        continue;
                    }
                    set(x + dx, y + dy, col);
                }
            }
        }
    }
    d
}

pub fn raster(v: &VecData, ex: Option<&VXf>, w: usize, h: usize) -> BTreeMap<usize, Px> {
    let m = Mat::new(&v.paths, &v.xf, ex, w, h);
    raster_paths(&v.paths, &m, w, h)
}

pub fn raster_full(v: &VecData, w: usize, h: usize) -> Vec<Px> {
    let mut out = vec![[0u8; 4]; w * h];
    for (i, c) in raster(v, None, w, h) {
        out[i] = c;
    }
    out
}

// ---------- 고르기·맞닿기 ----------

pub fn dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

/// 누른 자리의 맨 위 선
pub fn hit_path(paths: &[VPath], m: &Mat, q: [f64; 2], r: f64) -> Option<usize> {
    for i in (0..paths.len()).rev() {
        let p = &paths[i];
        let poly = flat(p, m);
        if poly.is_empty() {
            continue;
        }
        if poly.len() == 1 && (poly[0][0] - q[0]).hypot(poly[0][1] - q[1]) < r {
            return Some(i);
        }
        for k in 0..poly.len().saturating_sub(1) {
            if dist(q, poly[k], poly[k + 1]) < r {
                return Some(i);
            }
        }
        if p.closed && dist(q, poly[poly.len() - 1], poly[0]) < r {
            return Some(i);
        }
        if p.closed
            && p.fill.is_some()
            && inside(&poly, q[0], q[1])
            && !p.holes.iter().any(|h| inside(&flat_pts(h, true, m), q[0], q[1]))
        {
            return Some(i);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxF {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}
pub fn bbox(paths: &[VPath], ids: &[usize], m: &Mat) -> Option<BoxF> {
    let (mut x0, mut y0, mut x1, mut y1) = (1e9f64, 1e9f64, -1e9f64, -1e9f64);
    for &i in ids {
        if let Some(p) = paths.get(i) {
            for q in flat(p, m) {
                x0 = x0.min(q[0]);
                x1 = x1.max(q[0]);
                y0 = y0.min(q[1]);
                y1 = y1.max(q[1]);
            }
        }
    }
    (x1 >= x0).then_some(BoxF { x0: x0 - 0.5, y0: y0 - 0.5, x1: x1 + 0.5, y1: y1 + 0.5 })
}
/// 네 모서리 + 회전 손잡이
pub fn handles(b: &BoxF) -> [(&'static str, [f64; 2]); 5] {
    [
        ("nw", [b.x0, b.y0]),
        ("ne", [b.x1, b.y0]),
        ("sw", [b.x0, b.y1]),
        ("se", [b.x1, b.y1]),
        ("rot", [(b.x0 + b.x1) / 2.0, b.y0 - (1.2f64).max((b.y1 - b.y0) * 0.18)]),
    ]
}

type Seg = ([f64; 2], [f64; 2]);
fn segs(p: &VPath, m: &Mat) -> Vec<Seg> {
    let mut out = vec![];
    let mut add = |poly: Vec<[f64; 2]>, cl: bool| {
        if poly.len() == 1 {
            out.push((poly[0], poly[0]));
        }
        for k in 0..poly.len().saturating_sub(1) {
            out.push((poly[k], poly[k + 1]));
        }
        if cl && poly.len() > 2 {
            out.push((poly[poly.len() - 1], poly[0]));
        }
    };
    add(flat(p, m), p.closed);
    for h in &p.holes {
        add(flat_pts(h, true, m), true);
    }
    out
}
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let o = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        let v = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if v > 0.0 {
            1
        } else if v < 0.0 {
            -1
        } else {
            0
        }
    };
    o(a, b, c) != o(a, b, d) && o(c, d, a) != o(c, d, b)
}
fn seg_d(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64 {
    if cross(a, b, c, d) {
        0.0
    } else {
        dist(a, c, d).min(dist(b, c, d)).min(dist(c, a, b)).min(dist(d, a, b))
    }
}

/// 이어 고르기: 누른 선과 맞닿은 선을 꼬리 물듯 모두 모아요
pub fn linked(paths: &[VPath], m: &Mat, start: usize, tol: f64) -> HashSet<usize> {
    struct G {
        sg: Vec<Seg>,
        sb: Vec<[f64; 4]>,
        b: [f64; 4],
        poly: Option<Vec<[f64; 2]>>,
    }
    let g: Vec<G> = paths
        .iter()
        .map(|p| {
            let sg = segs(p, m);
            let mut b = [1e9f64, 1e9, -1e9, -1e9];
            let sb = sg
                .iter()
                .map(|(a, c)| {
                    let r = [a[0].min(c[0]), a[1].min(c[1]), a[0].max(c[0]), a[1].max(c[1])];
                    b = [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[2]), b[3].max(r[3])];
                    r
                })
                .collect();
            let poly = (p.closed && p.fill.is_some()).then(|| flat(p, m));
            G { sg, sb, b, poly }
        })
        .collect();
    let ov = |r: &[f64; 4], s: &[f64; 4]| r[0] - tol <= s[2] && s[0] - tol <= r[2] && r[1] - tol <= s[3] && s[1] - tol <= r[3];
    let touch = |a: &G, b: &G| -> bool {
        if a.sg.is_empty() || b.sg.is_empty() || !ov(&a.b, &b.b) {
            return false;
        }
        for i in 0..a.sg.len() {
            if !ov(&a.sb[i], &b.b) {
                continue;
            }
            for j in 0..b.sg.len() {
                if ov(&a.sb[i], &b.sb[j]) && seg_d(a.sg[i].0, a.sg[i].1, b.sg[j].0, b.sg[j].1) <= tol {
                    return true;
                }
            }
        }
        let in_a = |x: &G, y: &G| x.poly.as_ref().is_some_and(|p| inside(p, y.sg[0].0[0], y.sg[0].0[1]));
        in_a(a, b) || in_a(b, a)
    };
    let mut seen = HashSet::from([start]);
    let mut st = vec![start];
    while let Some(i) = st.pop() {
        for j in 0..g.len() {
            if !seen.contains(&j) && touch(&g[i], &g[j]) {
                seen.insert(j);
                st.push(j);
            }
        }
    }
    seen
}

/// 고른 선들 모양 바꾸기: 화면 좌표 함수 f 로 점·핸들·구멍을 옮겨요(처음 모양 s 에서)
pub fn xform_paths(dst: &mut [VPath], s: &[VPath], ids: &[usize], m: &Mat, f: &dyn Fn([f64; 2]) -> [f64; 2]) {
    let mv = |a: &Anchor| -> Anchor {
        let aa = m.f(a.x, a.y);
        let b = f(aa);
        let l = m.inv(b[0], b[1]);
        let fv = |v: [f64; 2]| -> [f64; 2] {
            if v[0] == 0.0 && v[1] == 0.0 {
                return [0.0; 2];
            }
            let t = m.v(v);
            let e = f([aa[0] + t[0], aa[1] + t[1]]);
            m.iv([e[0] - b[0], e[1] - b[1]])
        };
        Anchor { x: l[0], y: l[1], i: fv(a.i), o: fv(a.o) }
    };
    for &i in ids {
        if let (Some(src), Some(d)) = (s.get(i), dst.get_mut(i)) {
            let mut n = src.clone();
            n.pts = src.pts.iter().map(mv).collect();
            n.holes = src.holes.iter().map(|h| h.iter().map(mv).collect()).collect();
            *d = n;
        }
    }
}

// ---------- 붓 자취 → 매끈한 곡선 ----------

fn simplify(p: &[[f64; 2]], tol: f64) -> Vec<[f64; 2]> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    let (mut mi, mut md) = (0, 0.0);
    for (i, q) in p.iter().enumerate().take(p.len() - 1).skip(1) {
        let d = if len > 0.0 {
            (dy * q[0] - dx * q[1] + b[0] * a[1] - b[1] * a[0]).abs() / len
        } else {
            (q[0] - a[0]).hypot(q[1] - a[1])
        };
        if d > md {
            md = d;
            mi = i;
        }
    }
    if md > tol {
        let mut l = simplify(&p[..=mi], tol);
        l.pop();
        l.extend(simplify(&p[mi..], tol));
        l
    } else {
        vec![a, b]
    }
}

pub fn fit(raw: &[[f64; 2]], closed: bool) -> Vec<Anchor> {
    let mut p = simplify(raw, 0.55);
    if closed && p.len() > 3 {
        p.pop();
    }
    let n = p.len();
    (0..n)
        .map(|i| {
            let q = p[i];
            let pr = p[if closed { (i + n - 1) % n } else { i.saturating_sub(1) }];
            let nx = p[if closed { (i + 1) % n } else { (i + 1).min(n - 1) }];
            let (mut tin, mut tout) = ([0.0; 2], [0.0; 2]);
            if closed || (i > 0 && i < n - 1) {
                let v1 = [q[0] - pr[0], q[1] - pr[1]];
                let v2 = [nx[0] - q[0], nx[1] - q[1]];
                let (l1, l2) = (v1[0].hypot(v1[1]), v2[0].hypot(v2[1]));
                let cos = if l1 > 0.0 && l2 > 0.0 { (v1[0] * v2[0] + v1[1] * v2[1]) / (l1 * l2) } else { 1.0 };
                if cos > 0.34 {
                    let s = if l1 + l2 > 0.0 { l1 + l2 } else { 1.0 };
                    let t = [(nx[0] - pr[0]) / s, (nx[1] - pr[1]) / s];
                    tin = [-t[0] * l1 / 3.0, -t[1] * l1 / 3.0];
                    tout = [t[0] * l2 / 3.0, t[1] * l2 / 3.0];
                }
            }
            Anchor { x: q[0], y: q[1], i: tin, o: tout }
        })
        .collect()
}

pub fn snap_pt(x: f64, y: f64, snap: bool) -> [f64; 2] {
    if snap {
        [x.floor() + 0.5, y.floor() + 0.5]
    } else {
        [(x * 4.0).round() / 4.0, (y * 4.0).round() / 4.0]
    }
}

/// 도형: 0 = 직선, 1 = 사각형, 2 = 원
pub fn shape_pts(kind: u8, a: [f64; 2], b: [f64; 2], m: &Mat) -> (Vec<Anchor>, bool) {
    let loc = |x: f64, y: f64| {
        let l = m.inv(x, y);
        Anchor::at(l[0], l[1])
    };
    match kind {
        0 => (vec![loc(a[0], a[1]), loc(b[0], b[1])], false),
        1 => {
            let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
            (vec![loc(x0, y0), loc(x1, y0), loc(x1, y1), loc(x0, y1)], true)
        }
        _ => {
            let (cx, cy) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
            let (rx, ry) = ((b[0] - a[0]).abs() / 2.0, (b[1] - a[1]).abs() / 2.0);
            let k = 0.5523;
            let pts = [[cx, cy - ry, k * rx, 0.0], [cx + rx, cy, 0.0, k * ry], [cx, cy + ry, -k * rx, 0.0], [cx - rx, cy, 0.0, -k * ry]]
                .iter()
                .map(|&[x, y, hx, hy]| {
                    let mut p = loc(x, y);
                    p.o = m.iv([hx, hy]);
                    p.i = m.iv([-hx, -hy]);
                    p
                })
                .collect();
            (pts, true)
        }
    }
}

// ---------- 도트 → 벡터 ----------

/// 칸 덩어리 테두리를 칸 모서리를 따라 고리로 이어요(바깥 고리 + 구멍 고리들)
fn dt_loops(s: &HashSet<usize>, w: usize, h: usize) -> Vec<Vec<[i64; 2]>> {
    let mut e: Vec<((i64, i64), Vec<(i64, i64)>)> = vec![];
    let mut idx: HashMap<(i64, i64), usize> = HashMap::new();
    let mut add = |a: (i64, i64), b: (i64, i64)| {
        let k = *idx.entry(a).or_insert_with(|| {
            e.push((a, vec![]));
            e.len() - 1
        });
        e[k].1.push(b);
    };
    let mut ord: Vec<usize> = s.iter().copied().collect();
    ord.sort_unstable();
    for &i in &ord {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        let has = |j: Option<usize>| j.is_some_and(|j| s.contains(&j));
        if y == 0 || !has(i.checked_sub(w)) {
            add((x, y), (x + 1, y));
        }
        if x as usize == w - 1 || !has(Some(i + 1)) {
            add((x + 1, y), (x + 1, y + 1));
        }
        if y as usize == h - 1 || !has(Some(i + w)) {
            add((x + 1, y + 1), (x, y + 1));
        }
        if x == 0 || !has(i.checked_sub(1)) {
            add((x, y + 1), (x, y));
        }
    }
    let mut loops = vec![];
    for k0 in 0..e.len() {
        let start = e[k0].0;
        while let Some(mut c) = e[k0].1.pop() {
            let mut pts = vec![start];
            while c != start {
                pts.push(c);
                let Some(&k) = idx.get(&c) else { break };
                let Some(n) = e[k].1.pop() else { break };
                c = n;
            }
            loops.push(pts);
        }
    }
    loops
        .into_iter()
        .map(|l| {
            let n = l.len();
            (0..n)
                .filter(|&i| {
                    let (a, p, b) = (l[(i + n - 1) % n], l[i], l[(i + 1) % n]);
                    !((a.0 == p.0 && p.0 == b.0) || (a.1 == p.1 && p.1 == b.1))
                })
                .map(|i| [l[i].0, l[i].1])
                .collect::<Vec<_>>()
        })
        .filter(|l| l.len() >= 3)
        .collect()
}

fn dt_area(l: &[[f64; 2]]) -> f64 {
    let mut s = 0.0;
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}

fn dt_simplify(l: &[[f64; 2]], tol: f64) -> Vec<[f64; 2]> {
    if l.len() <= 4 {
        return l.to_vec();
    }
    fn dp(p: &[[f64; 2]], tol: f64) -> Vec<[f64; 2]> {
        if p.len() < 3 {
            return p.to_vec();
        }
        let (a, b) = (p[0], p[p.len() - 1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = {
            let l = dx.hypot(dy);
            if l == 0.0 {
                1.0
            } else {
                l
            }
        };
        let (mut mi, mut md) = (0, 0.0);
        for (i, q) in p.iter().enumerate().take(p.len() - 1).skip(1) {
            let d = (dy * q[0] - dx * q[1] + b[0] * a[1] - b[1] * a[0]).abs() / len;
            if d > md {
                md = d;
                mi = i;
            }
        }
        if md > tol {
            let mut r = dp(&p[..=mi], tol);
            r.pop();
            r.extend(dp(&p[mi..], tol));
            r
        } else {
            vec![a, b]
        }
    }
    let (mut far, mut fd) = (0, -1.0);
    for (i, q) in l.iter().enumerate().skip(1) {
        let d = (q[0] - l[0][0]).hypot(q[1] - l[0][1]);
        if d > fd {
            fd = d;
            far = i;
        }
    }
    let mut r = dp(&l[..=far], tol);
    r.pop();
    let mut second: Vec<[f64; 2]> = l[far..].to_vec();
    second.push(l[0]);
    let mut s2 = dp(&second, tol);
    s2.pop();
    r.extend(s2);
    if r.len() >= 3 {
        r
    } else {
        l.to_vec()
    }
}

/// 칸 → 벡터 선들(같은 색 4방향 덩어리마다 채운 모양 하나, 큰 덩어리 먼저)
pub fn trace(px: &[Px], mask: Option<&[bool]>, w: usize, h: usize, smooth: bool) -> Vec<VPath> {
    let inn = |i: usize| mask.is_none_or(|m| m[i]) && px[i][3] >= 128;
    let key = |i: usize| (px[i][0] as u32) << 16 | (px[i][1] as u32) << 8 | px[i][2] as u32;
    let mut seen = vec![false; w * h];
    let mut out: Vec<(usize, VPath)> = vec![];
    let base = new_id("p");
    for i0 in 0..w * h {
        if seen[i0] || !inn(i0) {
            continue;
        }
        let k = key(i0);
        let mut s = HashSet::from([i0]);
        let mut st = vec![i0];
        seen[i0] = true;
        while let Some(i) = st.pop() {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            for (xx, yy) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if xx < 0 || yy < 0 || xx >= w as i64 || yy >= h as i64 {
                    continue;
                }
                let j = yy as usize * w + xx as usize;
                if !seen[j] && inn(j) && key(j) == k {
                    seen[j] = true;
                    s.insert(j);
                    st.push(j);
                }
            }
        }
        let loops: Vec<Vec<[f64; 2]>> = dt_loops(&s, w, h)
            .into_iter()
            .map(|l| l.into_iter().map(|p| [p[0] as f64, p[1] as f64]).collect())
            .collect();
        if loops.is_empty() {
            continue;
        }
        let col = hex([(k >> 16) as u8, (k >> 8) as u8, k as u8, 255]);
        let id = format!("{base}{}", out.len());
        let mk = |ls: &[Vec<[f64; 2]>]| -> VPath {
            let mut ls = ls.to_vec();
            ls.sort_by(|a, b| dt_area(b).abs().total_cmp(&dt_area(a).abs()));
            let p = |l: &Vec<[f64; 2]>| l.iter().map(|q| Anchor::at(q[0], q[1])).collect::<Vec<_>>();
            VPath {
                id: id.clone(),
                col: col.clone(),
                w: 0,
                closed: true,
                fill: Some(col.clone()),
                pp: true,
                pts: p(&ls[0]),
                holes: ls[1..].iter().map(p).collect(),
            }
        };
        let mut path = mk(&loops);
        if smooth {
            let sl: Vec<Vec<[f64; 2]>> = loops.iter().map(|l| dt_simplify(l, 0.6)).collect();
            let sp = mk(&sl);
            let d = raster_paths(std::slice::from_ref(&sp), &Mat::ident(), w, h);
            let mut diff = s.iter().filter(|i| !d.contains_key(i)).count();
            diff += d.keys().filter(|i| !s.contains(i)).count();
            if diff as f64 <= (1f64).max(s.len() as f64 * 0.08) {
                path = sp;
            }
        }
        out.push((s.len(), path));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|o| o.1).collect()
}

/// 동작 장 키 사이 채우기(선형). 키가 하나면 모든 장이 그 값, 없으면 지워요.
pub fn interp(vx: &mut [Option<BTreeMap<String, VXf>>], id: &str) {
    let keys: Vec<usize> = (0..vx.len())
        .filter(|&i| vx[i].as_ref().and_then(|m| m.get(id)).is_some_and(|v| !v.auto))
        .collect();
    if keys.is_empty() {
        for f in vx.iter_mut() {
            if let Some(m) = f {
                m.remove(id);
                if m.is_empty() {
                    *f = None;
                }
            }
        }
        return;
    }
    let get = |vx: &[Option<BTreeMap<String, VXf>>], i: usize| vx[i].as_ref().and_then(|m| m.get(id)).copied().unwrap();
    for i in 0..vx.len() {
        if keys.contains(&i) {
            continue;
        }
        let p = keys.iter().rev().find(|&&k| k < i).copied();
        let n = keys.iter().find(|&&k| k > i).copied();
        let a = p.map(|k| get(vx, k));
        let b = n.map(|k| get(vx, k));
        let t = match (p, n) {
            (Some(p), Some(n)) => (i - p) as f64 / (n - p) as f64,
            _ => 0.0,
        };
        let r2 = |v: f64| (v * 100.0).round() / 100.0;
        let l = |f: fn(&VXf) -> f64| match (a, b) {
            (Some(a), Some(b)) => r2(f(&a) + (f(&b) - f(&a)) * t),
            (Some(a), None) => f(&a),
            (None, Some(b)) => f(&b),
            _ => 0.0,
        };
        let v = VXf { rot: l(|v| v.rot), tx: l(|v| v.tx), ty: l(|v| v.ty), s: l(|v| v.s), auto: true };
        vx[i].get_or_insert_with(BTreeMap::new).insert(id.to_string(), v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> VPath {
        VPath {
            id: "a".into(),
            col: "#000000".into(),
            w: 1,
            closed: false,
            fill: None,
            pp: true,
            pts: vec![Anchor::at(x0, y0), Anchor::at(x1, y1)],
            holes: vec![],
        }
    }

    #[test]
    fn raster_line_and_rotate() {
        let v = VecData { paths: vec![line(0.5, 0.5, 7.5, 0.5)], ..Default::default() };
        let d = raster(&v, None, 8, 8);
        assert_eq!(d.len(), 8);
        assert!((0..8).all(|x| d.contains_key(&x)));
        // 90° 돌리면 세로선
        let v2 = VecData { xf: VXf { rot: 90.0, ..Default::default() }, ..v };
        let d2 = raster(&v2, None, 8, 8);
        let xs: HashSet<usize> = d2.keys().map(|i| i % 8).collect();
        assert_eq!(xs.len(), 1);
    }

    #[test]
    fn trace_roundtrip() {
        let (w, h) = (10, 8);
        let mut px = vec![[0u8; 4]; w * h];
        for y in 1..6 {
            for x in 2..8 {
                px[y * w + x] = [200, 30, 30, 255];
            }
        }
        px[3 * w + 4] = [0, 0, 0, 0]; // 구멍
        px[7 * w + 9] = [0, 0, 255, 255];
        let p = trace(&px, None, w, h, false);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].holes.len(), 1);
        let d = raster_paths(&p, &Mat::ident(), w, h);
        for i in 0..w * h {
            assert_eq!(d.get(&i).copied().unwrap_or([0; 4])[3] > 0, px[i][3] > 0, "cell {i}");
        }
    }

    #[test]
    fn linked_and_fit() {
        let ps = vec![line(1.0, 1.0, 5.0, 1.0), line(5.2, 1.0, 5.2, 6.0), line(9.0, 9.0, 12.0, 9.0)];
        let g = linked(&ps, &Mat::ident(), 0, 0.75);
        assert!(g.contains(&1) && !g.contains(&2));
        let raw: Vec<[f64; 2]> = (0..40).map(|i| [i as f64 * 0.25, (i as f64 * 0.1).sin()]).collect();
        let f = fit(&raw, false);
        assert!(f.len() >= 2 && f.len() < 20);
    }

    #[test]
    fn interp_keys() {
        let mut vx: Vec<Option<BTreeMap<String, VXf>>> = vec![None; 5];
        vx[0] = Some(BTreeMap::from([("v".to_string(), VXf { rot: 0.0, ..Default::default() })]));
        vx[4] = Some(BTreeMap::from([("v".to_string(), VXf { rot: 40.0, ..Default::default() })]));
        interp(&mut vx, "v");
        assert_eq!(vx[2].as_ref().unwrap()["v"].rot, 20.0);
        assert!(vx[2].as_ref().unwrap()["v"].auto);
    }
}
