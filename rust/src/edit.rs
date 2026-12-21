//! 그리기 도구 추가분의 계산(웹 reduce.js, smudge.js, grad.js, tone.js, adjust.js, palette.js, selx.js, dscale.js, edit.js swap).
//! 화면과 상관없는 순수 계산만 있어요. 그림은 w×h 칸의 Px 배열이에요.

use crate::color::{lab64, lab_fit64, Px, CLEAR};
use crate::convert::{hsl2rgb, luma, rgb2hsl};
use std::collections::HashMap;

pub fn key(c: Px) -> u32 {
    (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}
pub fn unkey(k: u32) -> Px {
    [(k >> 16) as u8, (k >> 8) as u8, k as u8, 255]
}
fn f3(c: Px) -> [f64; 3] {
    [c[0] as f64, c[1] as f64, c[2] as f64]
}
fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}
fn px3(v: [f64; 3]) -> Px {
    [
        v[0].round().clamp(0.0, 255.0) as u8,
        v[1].round().clamp(0.0, 255.0) as u8,
        v[2].round().clamp(0.0, 255.0) as u8,
        255,
    ]
}

/// 4×4 바둑 무늬(Bayer) 문턱
pub const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
fn bayer(x: i32, y: i32) -> f64 {
    (BAYER[((y & 3) * 4 + (x & 3)) as usize] as f64 + 0.5) / 16.0
}

/// 칸 수를 세어 많이 쓴 색부터(같으면 처음 나온 순서)
pub fn count_colors(a: &[Px], m: Option<&[bool]>) -> Vec<(u32, usize)> {
    let mut order: Vec<u32> = vec![];
    let mut cnt: HashMap<u32, usize> = HashMap::new();
    for (i, p) in a.iter().enumerate() {
        if p[3] == 0 || m.is_some_and(|m| !m[i]) {
            continue;
        }
        let k = key(*p);
        let e = cnt.entry(k).or_insert_with(|| {
            order.push(k);
            0
        });
        *e += 1;
    }
    let mut v: Vec<(u32, usize)> = order.into_iter().map(|k| (k, cnt[&k])).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

/// 비슷한 색 묶기: 많이 쓴 색부터 대표로 삼고, 대표와 OKLab 거리 tol/100 안이면 그 대표에 넣어요.
/// 돌려주는 값: (색 → 대표색, 대표색 목록)
pub fn cluster(cols: &[(u32, usize)], tol: f64) -> (HashMap<u32, u32>, Vec<u32>) {
    let th = (tol / 100.0).powi(2);
    let mut reps: Vec<(u32, [f64; 3])> = vec![];
    let mut to = HashMap::new();
    for (k, _) in cols {
        let l = lab64(f3(unkey(*k)));
        let mut best = None;
        let mut bd = th;
        for r in &reps {
            let d = dist(l, r.1);
            if d <= bd {
                bd = d;
                best = Some(r.0);
            }
        }
        match best {
            Some(b) => {
                to.insert(*k, b);
            }
            None => reps.push((*k, l)),
        }
    }
    (to, reps.into_iter().map(|r| r.0).collect())
}

/// 색 줄이기: m 안의 칸 색을 비슷한 색끼리 합쳐요. (새 그림, 원래 색 수, 남은 색 수)
pub fn reduce_in(a: &[Px], m: &[bool], tol: i32) -> (Vec<Px>, usize, usize) {
    let cols = count_colors(a, Some(m));
    let (to, reps) = cluster(&cols, tol as f64);
    let mut b = a.to_vec();
    for (i, p) in b.iter_mut().enumerate() {
        if !m[i] || p[3] == 0 {
            continue;
        }
        if let Some(t) = to.get(&key(*p)) {
            let c = unkey(*t);
            *p = [c[0], c[1], c[2], p[3]];
        }
    }
    (b, cols.len(), reps.len())
}

/// 붓 모양 칸(크기 s). shape: 0 네모, 1 동그라미(5 이상), 2 마름모(문지르기 5)
pub fn foot(s: i32, shape: u8) -> Vec<(i32, i32)> {
    let o = (s - 1) >> 1;
    let r2 = (s as f64 / 2.0).powi(2) + 0.01;
    let mut v = vec![];
    for dy in 0..s {
        for dx in 0..s {
            let ok = match shape {
                1 => s < 5 || ((dx - o) as f64).powi(2) + ((dy - o) as f64).powi(2) <= r2,
                2 => s != 5 || (dx - o).abs() + (dy - o).abs() <= 3,
                _ => true,
            };
            if ok {
                v.push((dx - o, dy - o));
            }
        }
    }
    v
}

// ---------- 색 바꾸기 ----------
/// 바꿀 색 t 와 RGB 거리 tol 안인 칸(선택 영역 sel 안)
pub fn swap_match(a: &[Px], t: Px, tol: i32, sel: Option<&[bool]>) -> Vec<bool> {
    let t2 = (tol * tol) as i64;
    a.iter()
        .enumerate()
        .map(|(i, p)| {
            if p[3] == 0 || sel.is_some_and(|s| !s[i]) {
                return false;
            }
            let d = |k: usize| (p[k] as i64 - t[k] as i64).pow(2);
            d(0) + d(1) + d(2) <= t2
        })
        .collect()
}

/// 새 색 만들기. keep 이면 t 와의 밝기·채도·색상 차이를 cur 에 그대로 얹어요(HSL).
pub struct SwapColor {
    t: [f64; 3],
    c: [f64; 3],
    keep: bool,
    cur: Px,
    cache: HashMap<u32, Px>,
}
impl SwapColor {
    pub fn new(t: Px, cur: Px, keep: bool) -> Self {
        Self {
            t: rgb2hsl(f3(t)),
            c: rgb2hsl(f3(cur)),
            keep,
            cur,
            cache: HashMap::new(),
        }
    }
    pub fn get(&mut self, p: Px) -> Px {
        if !self.keep {
            return [self.cur[0], self.cur[1], self.cur[2], p[3]];
        }
        let k = key(p);
        let v = *self.cache.entry(k).or_insert_with(|| {
            let [h, s, l] = rgb2hsl(f3(p));
            let [th, ts, tl] = self.t;
            let [ch, cs, cl] = self.c;
            let dh = if s > 0.1 && ts > 0.1 {
                (h - th + 540.0) % 360.0 - 180.0
            } else {
                0.0
            };
            px3(hsl2rgb(ch + dh, (cs + (s - ts)).clamp(0.0, 1.0), (cl + (l - tl)).clamp(0.0, 1.0)))
        });
        [v[0], v[1], v[2], p[3]]
    }
}

// ---------- 문지르기 ----------
pub struct Smudge {
    pub size: i32,
    pub str: f64,
    pub pal: bool,
    /// 보이는 그림(바뀌는 대로 고쳐요)
    pub a: Vec<Px>,
    carry: HashMap<(i32, i32), Option<Vec<(u32, f64)>>>,
}
impl Smudge {
    pub fn new(a: Vec<Px>, size: i32, str: i32, pal: bool) -> Self {
        Self {
            size,
            str: str as f64 / 100.0,
            pal,
            a,
            carry: HashMap::new(),
        }
    }
    fn pick(&self, mix: &[(u32, f64)], x: i32, y: i32) -> Px {
        if !self.pal {
            let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
            for (k, w) in mix {
                let c = unkey(*k);
                r += c[0] as f64 * w;
                g += c[1] as f64 * w;
                b += c[2] as f64 * w;
            }
            return px3([r, g, b]);
        }
        let th = bayer(x, y);
        let mut acc = 0.0;
        for (k, w) in mix {
            acc += w;
            if th < acc {
                return unkey(*k);
            }
        }
        unkey(mix[mix.len() - 1].0)
    }
    /// 한 자리 문지르기. 칠할 칸 (i, 색) 목록을 돌려줘요.
    pub fn step(&mut self, px: i32, py: i32, first: bool, w: usize, h: usize, in_sel: &dyn Fn(usize) -> bool) -> Vec<(usize, Px)> {
        let mut out = vec![];
        let t = self.str;
        for (dx, dy) in foot(self.size, 2) {
            let (x, y) = (px + dx, py + dy);
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                continue;
            }
            let i = y as usize * w + x as usize;
            let a = self.a[i];
            let ck = (a[3] != 0).then(|| key(a));
            let kk = (dx, dy);
            if first || !in_sel(i) {
                self.carry.insert(kk, ck.map(|c| vec![(c, 1.0)]));
                continue;
            }
            let Some(Some(k)) = self.carry.get(&kk).cloned() else {
                if let Some(c) = ck {
                    self.carry.insert(kk, Some(vec![(c, 1.0)]));
                }
                continue;
            };
            let mix = if let Some(c) = ck {
                let mut m: Vec<(u32, f64)> = vec![];
                let mut add = |c: u32, v: f64| match m.iter_mut().find(|e| e.0 == c) {
                    Some(e) => e.1 += v,
                    None => m.push((c, v)),
                };
                for (c2, w2) in &k {
                    add(*c2, w2 * t);
                }
                add(c, 1.0 - t);
                let mut m: Vec<(u32, f64)> = m.into_iter().filter(|e| e.1 >= 0.04).collect();
                m.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                let sum: f64 = m.iter().map(|e| e.1).sum();
                for e in &mut m {
                    e.1 /= sum;
                }
                m
            } else if t >= 0.5 {
                k
            } else {
                continue;
            };
            let o = self.pick(&mix, x, y);
            self.a[i] = o;
            out.push((i, o));
            self.carry.insert(kk, Some(mix));
        }
        out
    }
}

// ---------- 그라데이션 ----------
/// 누른 칸과 같은 색으로 4방향 이어진 곳
pub fn same_area(a: &[Px], w: usize, h: usize, x: usize, y: usize) -> Vec<bool> {
    let i0 = y * w + x;
    let t = a[i0];
    let same = |p: Px| (t[3] == 0 && p[3] == 0) || p == t;
    let mut m = vec![false; w * h];
    m[i0] = true;
    let mut st = vec![i0];
    while let Some(i) = st.pop() {
        let (x, y) = (i % w, i / w);
        let mut go = |j: usize| {
            if !m[j] && same(a[j]) {
                m[j] = true;
                st.push(j);
            }
        };
        if x > 0 {
            go(i - 1);
        }
        if x + 1 < w {
            go(i + 1);
        }
        if y > 0 {
            go(i - w);
        }
        if y + 1 < h {
            go(i + w);
        }
    }
    m
}

/// 주색 → 보조색을 n단계로(OKLab)
pub fn grad_colors(a: Px, b: Px, n: usize) -> Vec<Px> {
    let (la, lb) = (lab64(f3(a)), lab64(f3(b)));
    (0..n)
        .map(|k| {
            let t = if n == 1 { 0.0 } else { k as f64 / (n - 1) as f64 };
            let l = la[0] + (lb[0] - la[0]) * t;
            let aa = la[1] + (lb[1] - la[1]) * t;
            let bb = la[2] + (lb[2] - la[2]) * t;
            px3(lab_fit64(l, aa.hypot(bb), bb.atan2(aa)))
        })
        .collect()
}

/// m 안을 (ax,ay)→(bx,by) 방향으로 칠한 색. radial = 원형.
#[allow(clippy::too_many_arguments)]
pub fn grad_fill(m: &[bool], w: usize, a: (i32, i32), b: (i32, i32), cols: &[Px], radial: bool, dither: bool) -> Vec<(usize, Px)> {
    let n = cols.len();
    let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
    let len2 = if dx * dx + dy * dy == 0.0 { 1.0 } else { dx * dx + dy * dy };
    let r = len2.sqrt();
    let mut out = vec![];
    for (i, on) in m.iter().enumerate() {
        if !on {
            continue;
        }
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let t = if radial {
            ((x - a.0) as f64).hypot((y - a.1) as f64) / r
        } else {
            ((x - a.0) as f64 * dx + (y - a.1) as f64 * dy) / len2
        }
        .clamp(0.0, 1.0);
        let f = t * (n - 1) as f64;
        let mut k = f.floor() as usize;
        if dither && k < n - 1 {
            if f - k as f64 > bayer(x, y) {
                k += 1;
            }
        } else {
            k = f.round() as usize;
        }
        out.push((i, cols[k.min(n - 1)]));
    }
    out
}

// ---------- 밝게·어둡게 ----------
#[derive(Clone, Copy, PartialEq)]
pub enum ToneMode {
    Natural,
    Keep,
    Soft,
}
impl ToneMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "keep" => Self::Keep,
            "soft" => Self::Soft,
            _ => Self::Natural,
        }
    }
}

pub fn tone_color(c: Px, dir: i32, st: i32, mode: ToneMode) -> Px {
    let [l, a, b] = lab64(f3(c));
    let cc = a.hypot(b);
    let mut h = b.atan2(a);
    let st = st as f64;
    let d = dir as f64;
    let nl = (l + d * 0.05 * st).clamp(0.0, 1.0);
    let nc = if dir < 0 {
        cc * match mode {
            ToneMode::Natural => 1.0 + 0.06 * st,
            ToneMode::Soft => 1.0 - 0.1 * st,
            ToneMode::Keep => 1.0,
        }
    } else {
        cc * (1.0 - if mode == ToneMode::Soft { 0.12 } else { 0.06 } * st)
    };
    if mode == ToneMode::Natural && cc > 0.02 {
        let tg: f64 = if dir < 0 { 4.6 } else { 1.75 };
        let dh = (tg - h).sin().atan2((tg - h).cos());
        h += dh.signum() * dh.abs().min(0.06 * st);
    }
    px3(lab_fit64(nl, nc.max(0.0), h))
}

/// cols 를 어둡게/밝게 한 색. pal 이 있으면 그림에 있는 색 중 골라요.
pub fn tone_map(cols: &[u32], dir: i32, st: i32, mode: ToneMode, pal: Option<&[(u32, [f64; 3])]>) -> HashMap<u32, Px> {
    let mut out = HashMap::new();
    for k in cols {
        let c = unkey(*k);
        let mut r = tone_color(c, dir, st, mode);
        if let Some(pal) = pal {
            let l0 = lab64(f3(c))[0];
            let t = lab64(f3(r));
            let mut best = None;
            let mut bd = 1e9;
            for (pk, pl) in pal {
                if if dir < 0 { pl[0] >= l0 - 0.015 } else { pl[0] <= l0 + 0.015 } {
                    continue;
                }
                let d = ((pl[0] - t[0]) * 0.5).powi(2) + ((pl[1] - t[1]) * 2.0).powi(2) + ((pl[2] - t[2]) * 2.0).powi(2);
                if d < bd {
                    bd = d;
                    best = Some(*pk);
                }
            }
            r = best.map_or(c, unkey);
        }
        out.insert(*k, r);
    }
    out
}

/// 그림에 쓴 색 목록(OKLab 같이)
pub fn pal_of(a: &[Px]) -> Vec<(u32, [f64; 3])> {
    let mut seen = std::collections::HashSet::new();
    let mut v = vec![];
    for p in a {
        if p[3] != 0 && seen.insert(key(*p)) {
            v.push((key(*p), lab64(f3(*p))));
        }
    }
    v
}

// ---------- 색 조정 ----------
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Adj {
    pub hue: f64,
    pub sat: f64,
    pub bri: f64,
    pub con: f64,
    pub cr: f64,
    pub cg: f64,
    pub cb: f64,
    pub cs: f64,
    pub cm: f64,
    pub ch: f64,
}
impl Adj {
    pub fn is_zero(&self) -> bool {
        *self == Adj::default()
    }
}

pub fn adj_color(c: Px, v: &Adj) -> Px {
    let r = (c[0] as f64 + v.cr * 0.6).clamp(0.0, 255.0);
    let g = (c[1] as f64 + v.cg * 0.6).clamp(0.0, 255.0);
    let b = (c[2] as f64 + v.cb * 0.6).clamp(0.0, 255.0);
    let [mut l, a, bb] = lab64([r, g, b]);
    let mut cc = a.hypot(bb);
    let mut h = bb.atan2(a);
    h += v.hue * std::f64::consts::PI / 180.0;
    cc *= 1.0 + v.sat / 100.0;
    l += v.bri / 100.0 * 0.35;
    l = 0.5 + (l - 0.5) * (1.0 + v.con / 100.0);
    l +=
        v.cs / 100.0 * 0.25 * (1.0 - l).powi(2) * 2.0 + v.cm / 100.0 * 0.25 * 4.0 * l * (1.0 - l) * 0.5 + v.ch / 100.0 * 0.25 * l * l * 2.0;
    let o = px3(lab_fit64(l.clamp(0.0, 1.0), cc.max(0.0), h));
    [o[0], o[1], o[2], c[3]]
}

/// 같은 색은 같은 결과(기억해 두고 써요)
pub fn adj_apply(a: &[Px], m: Option<&[bool]>, v: &Adj, skip: &dyn Fn(usize) -> bool) -> Vec<Px> {
    let mut memo: HashMap<u32, Px> = HashMap::new();
    let mut b = a.to_vec();
    if v.is_zero() {
        return b;
    }
    for (i, p) in b.iter_mut().enumerate() {
        if p[3] == 0 || m.is_some_and(|m| !m[i]) || skip(i) {
            continue;
        }
        let r = *memo.entry(key(*p)).or_insert_with(|| adj_color(*p, v));
        *p = [r[0], r[1], r[2], p[3]];
    }
    b
}

// ---------- 팔레트 합치기 ----------
#[derive(Clone, Copy, PartialEq)]
pub enum PalSort {
    Lum,
    Hue,
    Count,
}
pub fn pal_sorted(cols: &[(u32, usize)], sort: PalSort) -> Vec<u32> {
    let mut a: Vec<(u32, usize)> = cols.to_vec();
    match sort {
        PalSort::Count => a.sort_by(|x, y| y.1.cmp(&x.1)),
        PalSort::Hue => a.sort_by(|x, y| {
            let p = rgb2hsl(f3(unkey(x.0)));
            let q = rgb2hsl(f3(unkey(y.0)));
            let gp = if p[1] < 0.12 { -1.0 } else { (p[0] / 15.0).floor() };
            let gq = if q[1] < 0.12 { -1.0 } else { (q[0] / 15.0).floor() };
            gp.partial_cmp(&gq).unwrap().then(p[2].partial_cmp(&q[2]).unwrap())
        }),
        PalSort::Lum => a.sort_by(|x, y| luma(f3(unkey(x.0))).partial_cmp(&luma(f3(unkey(y.0)))).unwrap()),
    }
    a.into_iter().map(|e| e.0).collect()
}
/// 비슷한 색 묶음(2색 이상만). 첫 색이 대표.
pub fn pal_groups(cols: &[(u32, usize)], tol: f64) -> Vec<Vec<u32>> {
    let (to, reps) = cluster(cols, tol);
    let mut g: Vec<Vec<u32>> = reps.iter().map(|r| vec![*r]).collect();
    for (k, _) in cols {
        if let Some(r) = to.get(k) {
            if let Some(p) = reps.iter().position(|x| x == r) {
                g[p].push(*k);
            }
        }
    }
    g.into_iter().filter(|g| g.len() > 1).collect()
}
/// 색 바꾸기 표(색 → 새 색)를 그림에 적용
pub fn recolor(a: &[Px], to: &HashMap<u32, Px>) -> Vec<Px> {
    a.iter()
        .map(|p| match (p[3] != 0).then(|| to.get(&key(*p))).flatten() {
            Some(c) => [c[0], c[1], c[2], p[3]],
            None => *p,
        })
        .collect()
}

// ---------- 선택 더 하기 ----------
/// 1칸 넓히기(k>0)·줄이기(k<0), 4방향
pub fn grow(m: &[bool], w: usize, h: usize, k: i32) -> Vec<bool> {
    let at = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && m[y as usize * w + x as usize];
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let n = [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)];
            if k > 0 {
                m[i] || n.iter().any(|v| *v)
            } else {
                m[i] && n.iter().all(|v| *v)
            }
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Xf {
    RotR,
    RotL,
    Rot180,
    Up2,
    Down2,
    SkewR,
    SkewL,
}
impl Xf {
    pub fn label(self) -> &'static str {
        match self {
            Xf::RotR => "오른쪽으로 돌리기",
            Xf::RotL => "왼쪽으로 돌리기",
            Xf::Rot180 => "반 바퀴 돌리기",
            Xf::Up2 => "2배로 키우기",
            Xf::Down2 => "반으로 줄이기",
            Xf::SkewR => "오른쪽으로 기울이기",
            Xf::SkewL => "왼쪽으로 기울이기",
        }
    }
}

/// 떠 있는 조각(w×h, 빈 칸 = 안 고른 칸)을 바꿔요. 도트를 섞지 않아요.
pub fn xform(px: &[Px], w: usize, h: usize, xf: Xf, max: usize) -> Option<(Vec<Px>, usize, usize)> {
    let (wi, hi) = (w as i32, h as i32);
    let get = |x: i32, y: i32| -> Px {
        if x < 0 || y < 0 || x >= wi || y >= hi {
            CLEAR
        } else {
            px[(y * wi + x) as usize]
        }
    };
    let remap = |nw: usize, nh: usize, f: &dyn Fn(i32, i32) -> (i32, i32)| {
        let mut o = vec![CLEAR; nw * nh];
        for y in 0..nh {
            for x in 0..nw {
                let (sx, sy) = f(x as i32, y as i32);
                o[y * nw + x] = get(sx, sy);
            }
        }
        (o, nw, nh)
    };
    Some(match xf {
        Xf::RotR => remap(h, w, &|x, y| (y, hi - 1 - x)),
        Xf::RotL => remap(h, w, &|x, y| (wi - 1 - y, x)),
        Xf::Rot180 => remap(w, h, &|x, y| (wi - 1 - x, hi - 1 - y)),
        Xf::Up2 => {
            if w * 2 > max * 2 {
                return None;
            }
            remap(w * 2, h * 2, &|x, y| (x >> 1, y >> 1))
        }
        Xf::Down2 => {
            if w < 2 || h < 2 {
                return None;
            }
            remap(w.div_ceil(2), h.div_ceil(2), &|x, y| {
                let mut cnt: Vec<(u32, usize, (i32, i32))> = vec![];
                let mut best = None;
                let mut bn = 0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = (x * 2 + dx, y * 2 + dy);
                    let p = get(sx, sy);
                    if p[3] == 0 {
                        continue;
                    }
                    let k = key(p);
                    let v = match cnt.iter_mut().find(|e| e.0 == k) {
                        Some(e) => {
                            e.1 += 1;
                            e.1
                        }
                        None => {
                            cnt.push((k, 1, (sx, sy)));
                            1
                        }
                    };
                    if v > bn {
                        bn = v;
                        best = Some((sx, sy));
                    }
                }
                best.unwrap_or((x * 2, y * 2))
            })
        }
        Xf::SkewR => {
            let sh = (hi - 1) / 2;
            remap(w + sh as usize, h, &|x, y| (x - (hi - 1 - y) / 2, y))
        }
        Xf::SkewL => {
            let sh = (hi - 1) / 2;
            remap(w + sh as usize, h, &|x, y| (x - (sh - (hi - 1 - y) / 2), y))
        }
    })
}

// ---------- 도트 크기 자유롭게 ----------
/// 상자(bx,by,bw,bh) 안 그림을 nw×nh 로. 키울 땐 가까운 칸, 줄일 땐 많은 색(빈 칸이 절반 넘으면 빈 칸).
/// line 이면 가장 어두운 색 dk 가 있으면 그 색을 먼저.
#[allow(clippy::too_many_arguments)]
pub fn dz_resample(
    a: &[Px],
    w: usize,
    h: usize,
    bx: i32,
    by: i32,
    bw: usize,
    bh: usize,
    m: Option<&[bool]>,
    nw: usize,
    nh: usize,
    dk: Option<u32>,
) -> Vec<Px> {
    let mut out = vec![CLEAR; nw * nh];
    for y in 0..nh {
        for x in 0..nw {
            let sx0 = x * bw / nw;
            let sx1 = (sx0 + 1).max((x + 1) * bw / nw);
            let sy0 = y * bh / nh;
            let sy1 = (sy0 + 1).max((y + 1) * bh / nh);
            let mut cnt: Vec<(u32, usize)> = vec![];
            let (mut empty, mut tot, mut has_dk) = (0, 0, false);
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let (xx, yy) = (bx + sx as i32, by + sy as i32);
                    tot += 1;
                    if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 {
                        empty += 1;
                        continue;
                    }
                    let i = yy as usize * w + xx as usize;
                    if m.is_some_and(|m| !m[i]) || a[i][3] < 128 {
                        empty += 1;
                        continue;
                    }
                    let k = key(a[i]);
                    match cnt.iter_mut().find(|e| e.0 == k) {
                        Some(e) => e.1 += 1,
                        None => cnt.push((k, 1)),
                    }
                    if dk == Some(k) {
                        has_dk = true;
                    }
                }
            }
            if cnt.is_empty() || empty * 2 > tot {
                continue;
            }
            let best = if has_dk {
                dk.unwrap()
            } else {
                let mut b = cnt[0];
                for e in &cnt {
                    if e.1 > b.1 {
                        b = *e;
                    }
                }
                b.0
            };
            out[y * nw + x] = unkey(best);
        }
    }
    out
}

pub fn darkest(layers: &[&[Px]], m: Option<&[bool]>) -> Option<u32> {
    let mut dk = None;
    let mut dl = 1e9;
    for a in layers {
        for (i, p) in a.iter().enumerate() {
            if m.is_some_and(|m| !m[i]) || p[3] < 128 {
                continue;
            }
            let l = luma(f3(*p));
            if l < dl {
                dl = l;
                dk = Some(key(*p));
            }
        }
    }
    dk
}

/// 그림이 있는 상자(x, y, w, h)
pub fn content_box(layers: &[&[Px]], w: usize, m: Option<&[bool]>) -> Option<(i32, i32, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    let mut any = false;
    for a in layers {
        for (i, p) in a.iter().enumerate() {
            if m.is_some_and(|m| !m[i]) || p[3] < 128 {
                continue;
            }
            any = true;
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    any.then(|| (x0 as i32, y0 as i32, x1 - x0 + 1, y1 - y0 + 1))
}

/// 상자 안을 비우고 nw×nh 로 바꾼 조각을 같은 가운데에 찍어요. (새 그림, 찍힌 자리)
#[allow(clippy::too_many_arguments)]
pub fn dz_apply(
    a: &[Px],
    w: usize,
    h: usize,
    bx: (i32, i32, usize, usize),
    m: Option<&[bool]>,
    nw: usize,
    nh: usize,
    dk: Option<u32>,
) -> (Vec<Px>, Vec<bool>) {
    let (x0, y0, bw, bh) = bx;
    let mut b = a.to_vec();
    let r = dz_resample(a, w, h, x0, y0, bw, bh, m, nw, nh, dk);
    let nx = x0 + (bw as i32 - nw as i32).div_euclid(2);
    let ny = y0 + (bh as i32 - nh as i32).div_euclid(2);
    let mut nm = vec![false; w * h];
    for y in y0..y0 + bh as i32 {
        for x in x0..x0 + bw as i32 {
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                continue;
            }
            let i = y as usize * w + x as usize;
            if m.is_none_or(|m| m[i]) {
                b[i][3] = 0;
            }
        }
    }
    for y in 0..nh {
        for x in 0..nw {
            let (xx, yy) = (nx + x as i32, ny + y as i32);
            if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 {
                continue;
            }
            let i = yy as usize * w + xx as usize;
            nm[i] = true;
            let o = r[y * nw + x];
            if o[3] != 0 {
                b[i] = o;
            }
        }
    }
    (b, nm)
}


// ---------- 색상만 정리 · 고립 점 (웹 fx.js) ----------

/// 색상만 정리 결과
pub struct Tidy {
    pub b: Vec<Px>,
    pub ch: Vec<bool>,
    pub n: usize,
    pub from: usize,
    pub to: usize,
}

/// 많이 쓴 색부터 대표색으로 삼고(같은 수면 색 값이 작은 쪽), 대표와 OKLab 거리 강도/100 안의 색을
/// 가장 가까운 대표로 바꿔요. 완전 투명 칸·보호 칸은 빼고, 알파는 그대로.
pub fn tidy_colors(a: &[Px], m: Option<&[bool]>, prot: &dyn Fn(usize) -> bool, strength: u32) -> Tidy {
    let ok = |i: usize| a[i][3] != 0 && m.is_none_or(|m| m[i]) && !prot(i);
    let mut cnt: HashMap<u32, usize> = HashMap::new();
    for (i, c) in a.iter().enumerate() {
        if ok(i) {
            *cnt.entry(key(*c)).or_insert(0) += 1;
        }
    }
    let mut cs: Vec<(u32, usize)> = cnt.into_iter().collect();
    cs.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    let cs: Vec<(u32, [f64; 3])> = cs.into_iter().map(|(k, _)| (k, lab64(f3(unkey(k))))).collect();
    let th = (strength as f64 / 100.0).powi(2);
    let mut reps: Vec<(u32, [f64; 3])> = vec![];
    let mut to: HashMap<u32, u32> = HashMap::new();
    if strength > 0 {
        for c in &cs {
            let mut best: Option<u32> = None;
            let mut bd = f64::INFINITY;
            for r in &reps {
                let d = dist(c.1, r.1);
                if d <= th && d < bd {
                    bd = d;
                    best = Some(r.0);
                }
            }
            match best {
                Some(b) => {
                    to.insert(c.0, b);
                }
                None => reps.push(*c),
            }
        }
    }
    let mut b = a.to_vec();
    let mut ch = vec![false; a.len()];
    let mut n = 0;
    for i in 0..a.len() {
        if !ok(i) {
            continue;
        }
        if let Some(t) = to.get(&key(a[i])) {
            let u = unkey(*t);
            b[i] = [u[0], u[1], u[2], a[i][3]];
            ch[i] = true;
            n += 1;
        }
    }
    Tidy { b, ch, n, from: cs.len(), to: if strength > 0 { reps.len() } else { cs.len() } }
}

/// 둘레 8칸이 모두 비어 있는 점들
pub fn iso_scan(px: &[Px], w: usize, h: usize) -> Vec<usize> {
    let a = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && px[y as usize * w + x as usize][3] > 0;
    let mut c = vec![];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if !a(x, y) {
                continue;
            }
            let nb = (-1..=1).any(|dy| (-1..=1).any(|dx| (dx != 0 || dy != 0) && a(x + dx, y + dy)));
            if !nb {
                c.push(y as usize * w + x as usize);
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduce_merges_close() {
        let a = vec![[100, 100, 100, 255], [101, 100, 100, 255], [101, 100, 100, 255], [250, 0, 0, 255]];
        let (b, from, to) = reduce_in(&a, &[true; 4], 8);
        assert_eq!((from, to), (3, 2));
        assert_eq!(b[0], [101, 100, 100, 255]);
        assert_eq!(b[3], [250, 0, 0, 255]);
    }

    #[test]
    fn xform_rot_and_skew() {
        let a = vec![
            [1, 0, 0, 255],
            [2, 0, 0, 255],
            [3, 0, 0, 255],
            [4, 0, 0, 255],
            [5, 0, 0, 255],
            [6, 0, 0, 255],
        ];
        // 3×2 → 오른쪽으로 돌리면 2×3
        let (r, w, h) = xform(&a, 3, 2, Xf::RotR, 64).unwrap();
        assert_eq!((w, h), (2, 3));
        assert_eq!(r[0][0], 4);
        assert_eq!(r[1][0], 1);
        let (_, w, _) = xform(&a, 3, 2, Xf::SkewR, 64).unwrap();
        assert_eq!(w, 3);
        let (r, w, h) = xform(&a, 3, 2, Xf::Up2, 64).unwrap();
        assert_eq!((w, h, r[7][0]), (6, 4, 1));
    }

    #[test]
    fn grow_shrink() {
        let mut m = vec![false; 25];
        m[12] = true;
        let g = grow(&m, 5, 5, 1);
        assert_eq!(g.iter().filter(|v| **v).count(), 5);
        assert_eq!(grow(&g, 5, 5, -1).iter().filter(|v| **v).count(), 1);
    }

    #[test]
    fn grad_ends() {
        let c = grad_colors([0, 0, 0, 255], [255, 255, 255, 255], 3);
        assert_eq!(c[0], [0, 0, 0, 255]);
        assert_eq!(c[2], [255, 255, 255, 255]);
    }

    #[test]
    fn dz_half() {
        let a = vec![[9, 9, 9, 255]; 16];
        let (b, nm) = dz_apply(&a, 4, 4, (0, 0, 4, 4), None, 2, 2, None);
        assert_eq!(b.iter().filter(|p| p[3] != 0).count(), 4);
        assert_eq!(nm.iter().filter(|v| **v).count(), 4);
    }

    #[test]
    fn tidy_and_iso() {
        let mut a = vec![[0u8; 4]; 16];
        for i in 0..6 {
            a[i] = [100, 50, 50, 255];
        }
        a[6] = [102, 50, 50, 255];
        a[15] = [0, 0, 255, 255];
        let t = tidy_colors(&a, None, &|_| false, 6);
        assert_eq!((t.from, t.to, t.n), (3, 2, 1));
        assert_eq!(t.b[6], [100, 50, 50, 255]);
        let t0 = tidy_colors(&a, None, &|_| false, 0);
        assert_eq!(t0.n, 0);
        assert_eq!(iso_scan(&a, 4, 4), vec![15]);
    }
}

/// 마술봉 '선은 선 전체'(웹 wandLineMask): 누른 칸이 가는 선이면 같은 색 4방향 덩어리 대신
/// 8방향으로 비슷한 색(OKLab 거리 ≤ tol/100)까지 이어진 선 전체를 골라요. 굵은 면이면 None.
pub fn wand_line_mask(a: &[Px], w: usize, h: usize, x: usize, y: usize, tol: i32) -> Option<Vec<bool>> {
    let i0 = y * w + x;
    if a[i0][3] == 0 {
        return None;
    }
    let k0 = key(a[i0]);
    let mut r = vec![false; w * h];
    let mut st = vec![i0];
    r[i0] = true;
    let mut n = 1usize;
    let nb4 = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)];
    let inb = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h;
    while let Some(i) = st.pop() {
        let (cx, cy) = ((i % w) as i32, (i / w) as i32);
        for (dx, dy) in nb4 {
            let (xx, yy) = (cx + dx, cy + dy);
            if !inb(xx, yy) {
                continue;
            }
            let j = yy as usize * w + xx as usize;
            if !r[j] && a[j][3] > 0 && key(a[j]) == k0 {
                r[j] = true;
                n += 1;
                st.push(j);
            }
        }
    }
    let mut inner = 0usize;
    for i in 0..w * h {
        if !r[i] {
            continue;
        }
        let (cx, cy) = ((i % w) as i32, (i / w) as i32);
        if nb4.iter().all(|(dx, dy)| inb(cx + dx, cy + dy) && r[(cy + dy) as usize * w + (cx + dx) as usize]) {
            inner += 1;
        }
    }
    if n >= 6 && inner as f64 / n as f64 > 0.3 {
        return None;
    }
    let l0 = lab64([a[i0][0] as f64, a[i0][1] as f64, a[i0][2] as f64]);
    let tol = tol as f64 / 100.0;
    let mut memo: HashMap<u32, bool> = HashMap::new();
    let mut m = vec![false; w * h];
    m[i0] = true;
    st.push(i0);
    while let Some(i) = st.pop() {
        let (cx, cy) = ((i % w) as i32, (i / w) as i32);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let (xx, yy) = (cx + dx, cy + dy);
                if !inb(xx, yy) {
                    continue;
                }
                let j = yy as usize * w + xx as usize;
                if m[j] || a[j][3] == 0 {
                    continue;
                }
                let c = a[j];
                let near = *memo.entry(key(c)).or_insert_with(|| {
                    let l = lab64([c[0] as f64, c[1] as f64, c[2] as f64]);
                    ((l[0] - l0[0]).powi(2) + (l[1] - l0[1]).powi(2) + (l[2] - l0[2]).powi(2)).sqrt() <= tol + 1e-9
                });
                if near {
                    m[j] = true;
                    st.push(j);
                }
            }
        }
    }
    Some(m)
}
