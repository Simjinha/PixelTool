//! 이미지 → 도트 변환 (웹 convert.js · view.js convertInto 를 옮김)
//! 배경 지우기 → 그림 상자 → 칸에 맞추기(대표색·윤곽 우선·평균·가운데 점, 선 1칸 잇기) 또는 그대로 쓰기(rawFit/그대로 열기)
//! → 색 보정 → 팔레트(색 줄이기) → 떨어진 점 지우기 → 마무리(비슷한 색 합치기·가장 어두운 색 강조·외곽 정리·두 겹 선).
//! 외곽선은 따로(outline_cells): 지금 보이는 그림을 기준으로 만들어요.

use crate::color::{lab64, lab_fit64, unhex, Px};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ConvSettings {
    pub bg: bool,
    pub tol: i32,
    /// "edge" 가장자리와 이어진 곳만 / "all" 같은 색 전부
    pub bg_mode: String,
    pub pad: i32,
    /// "bottom" / "center"
    pub align: String,
    /// "mode" 대표색 / "edge" 윤곽 우선 / "avg" 평균 / "center" 가운데 점
    pub method: String,
    pub thr: i32,
    /// "auto" / "mono" / "gb" / "pico" / "sweetie" / "none"
    pub pal: String,
    pub k: usize,
    pub sat: i32,
    pub con: i32,
    pub bri: i32,
    /// "none" / "outer" / "inner"
    pub outline: String,
    pub ol_auto: bool,
    pub ol_color: String,
    pub clean: bool,
    pub raw: bool,
    pub ol_w: u8,
    pub ol_corner: u8,
    /// "one" / "shade"
    pub ol_tone: String,
    pub ol_thin: bool,
    pub ol_jag: bool,
    pub raw_clean: bool,
    pub edge_col: bool,
    pub spike: bool,
    pub dark_uni: bool,
    pub dark_boost: i32,
    pub merge: i32,
    pub line_fix: bool,
    pub ol_dark: i32,
    pub ol_sat: i32,
    /// "cool" / "warm" / "none"
    pub ol_hue: String,
    pub exact: bool,
    pub raw_fx: bool,
    pub ex_place: bool,
    pub ex_a: [i32; 2],
}

impl Default for ConvSettings {
    fn default() -> Self {
        Self {
            bg: true,
            tol: 40,
            bg_mode: "edge".into(),
            pad: 1,
            align: "bottom".into(),
            method: "edge".into(),
            thr: 40,
            pal: "auto".into(),
            k: 12,
            sat: 15,
            con: 10,
            bri: 0,
            outline: "none".into(),
            ol_auto: true,
            ol_color: "#2a1a12".into(),
            clean: true,
            raw: false,
            ol_w: 1,
            ol_corner: 4,
            ol_tone: "one".into(),
            ol_thin: false,
            ol_jag: false,
            raw_clean: false,
            edge_col: false,
            spike: false,
            dark_uni: false,
            dark_boost: 0,
            merge: 0,
            line_fix: true,
            ol_dark: 4,
            ol_sat: 50,
            ol_hue: "cool".into(),
            exact: false,
            raw_fx: false,
            ex_place: false,
            ex_a: [1, 1],
        }
    }
}

pub const INK: [f64; 3] = [41.0, 51.0, 31.0];
pub const PAPER: [f64; 3] = [194.0, 206.0, 163.0];

/// 변환 설정 묶음(웹 PRESETS): off = 보정 끔, legacy = 기존 기본값, more = 색 수만 늘리기
pub fn apply_preset(s: &mut ConvSettings, k: &str) {
    s.pal = "auto".into();
    match k {
        "off" => {
            s.k = 24;
            s.sat = 0;
            s.con = 0;
            s.bri = 0;
            s.dark_boost = 0;
            s.dark_uni = false;
            s.line_fix = false;
        }
        "legacy" => {
            s.k = 12;
            s.sat = 15;
            s.con = 10;
            s.bri = 0;
        }
        _ => {
            s.k = 24;
            s.sat = 15;
            s.con = 10;
            s.bri = 0;
        }
    }
}

pub fn preset_pal(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "gb" => &["#0f380f", "#306230", "#8bac0f", "#9bbc0f"],
        "pico" => &[
            "#000000", "#1d2b53", "#7e2553", "#008751", "#ab5236", "#5f574f", "#c2c3c7", "#fff1e8", "#ff004d", "#ffa300", "#ffec27",
            "#00e436", "#29adff", "#83769c", "#ff77a8", "#ffccaa",
        ],
        "sweetie" => &[
            "#1a1c2c", "#5d275d", "#b13e53", "#ef7d57", "#ffcd75", "#a7f070", "#38b764", "#257179", "#29366f", "#3b5dc9", "#41a6f6",
            "#73eff7", "#f4f4f4", "#94b0c2", "#566c86", "#333c57",
        ],
        _ => return None,
    })
}

/// 원본 이미지(곧은 알파 RGBA)
#[derive(Clone)]
pub struct Src {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BBox {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

/// 변환 뒤 알려 줄 내용
#[derive(Clone, Default, Debug)]
pub struct ConvInfo {
    pub bg_color: Option<[f64; 3]>,
    pub bg_transparent: bool,
    pub empty: bool,
    pub raw: Option<RawInfo>,
    pub exact: usize,
    pub line_fit: bool,
    pub merge: Option<(usize, usize)>,
    pub colors: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RawInfo {
    pub f: usize,
    pub cw: usize,
    pub ch: usize,
    pub shrunk: bool,
    pub tight: bool,
}

pub fn luma(c: [f64; 3]) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}
fn labf(c: [f64; 3]) -> [f64; 3] {
    lab64(c)
}
fn d2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}
fn hexf(s: &str) -> [f64; 3] {
    let p = unhex(s).unwrap_or([0, 0, 0, 255]);
    [p[0] as f64, p[1] as f64, p[2] as f64]
}

pub fn rgb2hsl(c: [f64; 3]) -> [f64; 3] {
    let (r, g, b) = (c[0] / 255.0, c[1] / 255.0, c[2] / 255.0);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let l = (mx + mn) / 2.0;
    let (mut h, mut s) = (0.0, 0.0);
    if mx != mn {
        let d = mx - mn;
        s = if l > 0.5 { d / (2.0 - mx - mn) } else { d / (mx + mn) };
        h = if mx == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if mx == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h *= 60.0;
    }
    [h, s, l]
}

pub fn hsl2rgb(h: f64, s: f64, l: f64) -> [f64; 3] {
    let h = (h % 360.0 + 360.0) % 360.0 / 360.0;
    if s == 0.0 {
        return [l * 255.0; 3];
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |t: f64| {
        let t = (t + 1.0) % 1.0;
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [f(h + 1.0 / 3.0) * 255.0, f(h) * 255.0, f(h - 1.0 / 3.0) * 255.0]
}

/// N×N 칸 작업판. o = RGBA 바이트(웹의 Uint8ClampedArray와 같은 모양)
pub struct Grid {
    pub n: usize,
    pub o: Vec<u8>,
}

fn put(o: &mut [u8], i: usize, c: [f64; 3]) {
    o[i * 4] = u8c(c[0]);
    o[i * 4 + 1] = u8c(c[1]);
    o[i * 4 + 2] = u8c(c[2]);
}
fn getc(o: &[u8], i: usize) -> [f64; 3] {
    [o[i * 4] as f64, o[i * 4 + 1] as f64, o[i * 4 + 2] as f64]
}

pub fn sc(n: usize) -> usize {
    ((n as f64 / 32.0).round() as usize).max(1)
}
fn pad_n(s: &ConvSettings, n: usize) -> usize {
    s.pad.max(0) as usize * sc(n).min(2)
}

// ---------- 배경 지우기 ----------
pub fn remove_bg(s: &ConvSettings, d: &mut [u8], w: usize, h: usize, info: &mut ConvInfo) {
    let mut cnt: HashMap<u32, [f64; 4]> = HashMap::new();
    let (mut tr, mut tot) = (0, 0);
    let mut border = vec![];
    for x in 0..w {
        border.push(x);
        border.push((h - 1) * w + x);
    }
    for y in 1..h.saturating_sub(1) {
        border.push(y * w);
        border.push(y * w + w - 1);
    }
    for &p in &border {
        tot += 1;
        let i = p * 4;
        if d[i + 3] < 128 {
            tr += 1;
            continue;
        }
        let k = ((d[i] as u32 >> 3) << 10) | ((d[i + 1] as u32 >> 3) << 5) | (d[i + 2] as u32 >> 3);
        let e = cnt.entry(k).or_insert([0.0; 4]);
        e[0] += 1.0;
        e[1] += d[i] as f64;
        e[2] += d[i + 1] as f64;
        e[3] += d[i + 2] as f64;
    }
    if tr as f64 > tot as f64 * 0.5 || cnt.is_empty() {
        info.bg_transparent = true;
        return;
    }
    let best = cnt.values().fold([0.0f64; 4], |b, e| if e[0] > b[0] { *e } else { b });
    let bc = [(best[1] / best[0]), (best[2] / best[0]), (best[3] / best[0])];
    let t2 = (s.tol * s.tol) as f64;
    let near = |d: &[u8], p: usize| {
        let i = p * 4;
        d[i + 3] >= 128 && d2([d[i] as f64, d[i + 1] as f64, d[i + 2] as f64], bc) <= t2
    };
    if s.bg_mode == "all" {
        for p in 0..w * h {
            if near(d, p) {
                d[p * 4 + 3] = 0;
            }
        }
    } else {
        let mut seen = vec![false; w * h];
        let mut st = vec![];
        for &p in &border {
            if !seen[p] && near(d, p) {
                seen[p] = true;
                st.push(p);
            }
        }
        while let Some(p) = st.pop() {
            d[p * 4 + 3] = 0;
            let x = p % w;
            let y = p / w;
            let mut go = |q: usize, d: &[u8]| {
                if !seen[q] && near(d, q) {
                    seen[q] = true;
                    st.push(q);
                }
            };
            if x > 0 {
                go(p - 1, d);
            }
            if x + 1 < w {
                go(p + 1, d);
            }
            if y > 0 {
                go(p - w, d);
            }
            if y + 1 < h {
                go(p + w, d);
            }
        }
    }
    if s.tol > 0 {
        let t3 = ((s.tol * 2) * (s.tol * 2)) as f64;
        let mut rm = vec![];
        let a = |d: &[u8], i: usize| d[i + 3] == 0;
        for p in 0..w * h {
            let i = p * 4;
            let x = p % w;
            if d[i + 3] < 128 {
                continue;
            }
            if !((x > 0 && a(d, i - 4)) || (x + 1 < w && a(d, i + 4)) || (p >= w && a(d, i - w * 4)) || (p + w < w * h && a(d, i + w * 4)))
            {
                continue;
            }
            if d2([d[i] as f64, d[i + 1] as f64, d[i + 2] as f64], bc) <= t3 {
                rm.push(i);
            }
        }
        for i in rm {
            d[i + 3] = 0;
        }
    }
    info.bg_color = Some(bc);
}

pub fn bbox(d: &[u8], w: usize, h: usize) -> Option<BBox> {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if d[(y * w + x) * 4 + 3] >= 128 {
                any = true;
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    any.then_some(BBox {
        x0,
        y0,
        x1: x1 + 1,
        y1: y1 + 1,
    })
}

struct Xf {
    k: f64,
    ox: f64,
    oy: f64,
}
fn xf_for(s: &ConvSettings, n: usize, bb: &BBox) -> Xf {
    let p = pad_n(s, n) as f64;
    let nf = n as f64;
    let inner = (nf - 2.0 * p).max(1.0);
    let (bw, bh) = ((bb.x1 - bb.x0) as f64, (bb.y1 - bb.y0) as f64);
    let k = bw.max(bh) / inner;
    let (cw, ch) = (bw / k, bh / k);
    let ox = ((nf - cw) / 2.0).round();
    let oy = if s.align == "bottom" {
        nf - p - ch.ceil()
    } else {
        ((nf - ch) / 2.0).round()
    };
    Xf { k, ox, oy }
}

/// 색 묶음(넣은 순서를 지켜요: 개수가 같으면 먼저 나온 색 — 웹의 Map과 같게)
#[derive(Default)]
struct Bins {
    idx: HashMap<u32, usize>,
    v: Vec<[f64; 4]>,
}
impl Bins {
    fn new() -> Self {
        Self::default()
    }
    fn values(&self) -> impl Iterator<Item = &[f64; 4]> {
        self.v.iter()
    }
}
fn add_bin(m: &mut Bins, r: u8, g: u8, b: u8) {
    let q = ((r as u32 >> 4) << 8) | ((g as u32 >> 4) << 4) | (b as u32 >> 4);
    let n = m.v.len();
    let i = *m.idx.entry(q).or_insert(n);
    if i == n {
        m.v.push([0.0; 4]);
    }
    let e = &mut m.v[i];
    e[0] += 1.0;
    e[1] += r as f64;
    e[2] += g as f64;
    e[3] += b as f64;
}
fn mode_of(m: &Bins) -> Option<[f64; 3]> {
    let mut best: Option<&[f64; 4]> = None;
    for e in &m.v {
        if best.is_none_or(|b| e[0] > b[0]) {
            best = Some(e);
        }
    }
    best.map(|b| [(b[1] / b[0]), (b[2] / b[0]), (b[3] / b[0])])
}

/// 웹 Uint8ClampedArray처럼(반올림은 짝수 쪽)
fn u8c(v: f64) -> u8 {
    if v.is_nan() {
        return 0;
    }
    v.clamp(0.0, 255.0).round_ties_even() as u8
}

fn cell_span(sx: f64, k: f64, lim: usize) -> (i64, i64, usize, usize) {
    let a0 = (sx + 1e-6).floor() as i64;
    let a1 = (a0 + 1).max((sx + k - 1e-6).ceil() as i64);
    (a0, a1, a0.max(0) as usize, (a1.min(lim as i64)).max(0) as usize)
}

pub fn downscale(s: &ConvSettings, d: &[u8], w: usize, h: usize, bb: &BBox, g: &mut Grid) {
    let n = g.n;
    let Xf { k, ox, oy } = xf_for(s, n, bb);
    for cy in 0..n {
        for cx in 0..n {
            let sx = bb.x0 as f64 + (cx as f64 - ox) * k;
            let sy = bb.y0 as f64 + (cy as f64 - oy) * k;
            let (ax0, ax1, x0, x1) = cell_span(sx, k, w);
            let (ay0, ay1, y0, y1) = cell_span(sy, k, h);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let tot = ((ax1 - ax0) * (ay1 - ay0)) as f64;
            let mut bins = Bins::new();
            let (mut op, mut sr, mut sg, mut sb) = (0f64, 0f64, 0f64, 0f64);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * w + x) * 4;
                    if d[i + 3] < 128 {
                        continue;
                    }
                    op += 1.0;
                    sr += d[i] as f64;
                    sg += d[i + 1] as f64;
                    sb += d[i + 2] as f64;
                    add_bin(&mut bins, d[i], d[i + 1], d[i + 2]);
                }
            }
            if op == 0.0 || op / tot * 100.0 < s.thr as f64 {
                continue;
            }
            let mut c: Option<[f64; 3]> = None;
            if s.method == "avg" {
                c = Some([sr / op, sg / op, sb / op]);
            } else if s.method == "center" {
                let x = ((sx + k / 2.0).floor() as i64).clamp(0, w as i64 - 1) as usize;
                let y = ((sy + k / 2.0).floor() as i64).clamp(0, h as i64 - 1) as usize;
                let i = (y * w + x) * 4;
                if d[i + 3] >= 128 {
                    c = Some([d[i] as f64, d[i + 1] as f64, d[i + 2] as f64]);
                }
            }
            let c = match c {
                Some(c) => c,
                None => {
                    let mut c = mode_of(&bins).unwrap();
                    if s.method == "edge" && luma(c) < 225.0 {
                        let ml = luma(c);
                        let (mut dn, mut dr, mut dg, mut db) = (0f64, 0f64, 0f64, 0f64);
                        for e in bins.values() {
                            let l = luma([(e[1] / e[0]), (e[2] / e[0]), (e[3] / e[0])]);
                            if l < ml * 0.6 && l < 110.0 {
                                dn += e[0];
                                dr += e[1];
                                dg += e[2];
                                db += e[3];
                            }
                        }
                        if dn >= op * 0.22 {
                            c = [(dr / dn), (dg / dn), (db / dn)];
                        }
                    }
                    c
                }
            };
            let o = cy * n + cx;
            put(&mut g.o, o, c);
            g.o[o * 4 + 3] = 255;
        }
    }
}

/// 선 살려 줄이기(윤곽 우선 + line_fix). 칸이 선 굵기보다 훨씬 크면 false(→ downscale).
pub fn line_fit(s: &ConvSettings, d: &[u8], w: usize, h: usize, bb: &BBox, g: &mut Grid) -> bool {
    let n = g.n;
    let Xf { k, ox, oy } = xf_for(s, n, bb);
    let wh = w * h;
    const DK: f64 = 110.0;
    let opq = |i: usize| d[i * 4 + 3] >= 128;
    let lu = |i: usize| 0.299 * d[i * 4] as f64 + 0.587 * d[i * 4 + 1] as f64 + 0.114 * d[i * 4 + 2] as f64;
    let (bx0, by0, bx1, by1) = (
        bb.x0.saturating_sub(1),
        bb.y0.saturating_sub(1),
        (bb.x1 + 1).min(w),
        (bb.y1 + 1).min(h),
    );
    let mut m = vec![0u8; wh];
    for y in by0..by1 {
        for x in bx0..bx1 {
            let i = y * w + x;
            if opq(i) && lu(i) < DK {
                m[i] = 1;
            }
        }
    }
    // 어두운 덩어리(8방향)
    let mut comp = vec![-1i32; wh];
    let mut c_a: Vec<usize> = vec![];
    let min_a = (0.35 * k * k).max(2.0);
    for y in by0..by1 {
        for x in bx0..bx1 {
            let i0 = y * w + x;
            if m[i0] == 0 || comp[i0] >= 0 {
                continue;
            }
            let id = c_a.len() as i32;
            let mut st = vec![i0];
            let mut px = vec![];
            comp[i0] = id;
            while let Some(i) = st.pop() {
                px.push(i);
                let (ix, iy) = ((i % w) as i64, (i / w) as i64);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (xx, yy) = (ix + dx, iy + dy);
                        if xx < 0 || yy < 0 || xx >= w as i64 || yy >= h as i64 {
                            continue;
                        }
                        let j = yy as usize * w + xx as usize;
                        if m[j] != 0 && comp[j] < 0 {
                            comp[j] = id;
                            st.push(j);
                        }
                    }
                }
            }
            c_a.push(px.len());
            if (px.len() as f64) < min_a {
                for i in px {
                    m[i] = 0;
                    comp[i] = -1;
                }
            }
        }
    }
    // 선 굵기(거리)
    let mut dt = vec![0f64; wh];
    for y in by0..by1 {
        for x in bx0..bx1 {
            let i = y * w + x;
            if m[i] == 0 {
                continue;
            }
            let mut v = 1e9f64;
            if x > 0 {
                v = v.min(dt[i - 1] + 1.0);
            }
            if y > 0 {
                v = v.min(dt[i - w] + 1.0);
                if x > 0 {
                    v = v.min(dt[i - w - 1] + 1.414);
                }
                if x + 1 < w {
                    v = v.min(dt[i - w + 1] + 1.414);
                }
            }
            dt[i] = if x > 0 && y > 0 { v } else { v.min(1.0) };
        }
    }
    for y in (by0..by1).rev() {
        for x in (bx0..bx1).rev() {
            let i = y * w + x;
            if m[i] == 0 {
                continue;
            }
            let mut v = dt[i];
            if x + 1 < w {
                v = v.min(dt[i + 1] + 1.0);
            }
            if y + 1 < h {
                v = v.min(dt[i + w] + 1.0);
                if x + 1 < w {
                    v = v.min(dt[i + w + 1] + 1.414);
                }
                if x > 0 {
                    v = v.min(dt[i + w - 1] + 1.414);
                }
            }
            dt[i] = v;
        }
    }
    // 덩어리마다 선 색
    let mut c_s = vec![[0f64; 8]; c_a.len()];
    for y in by0..by1 {
        for x in bx0..bx1 {
            let i = y * w + x;
            if m[i] == 0 {
                continue;
            }
            let s_ = &mut c_s[comp[i] as usize];
            let q = i * 4;
            let o = if dt[i] >= 2.0 { 0 } else { 4 };
            s_[o] += d[q] as f64;
            s_[o + 1] += d[q + 1] as f64;
            s_[o + 2] += d[q + 2] as f64;
            s_[o + 3] += 1.0;
        }
    }
    let mut c_col: Vec<Option<[f64; 3]>> = c_s
        .iter()
        .map(|s| {
            if s[3] > 0.0 {
                Some([(s[0] / s[3]), (s[1] / s[3]), (s[2] / s[3])])
            } else if s[7] > 0.0 {
                Some([(s[4] / s[7]), (s[5] / s[7]), (s[6] / s[7])])
            } else {
                None
            }
        })
        .collect();
    {
        let mut big: Option<usize> = None;
        for c in 0..c_a.len() {
            if c_col[c].is_some() && big.is_none_or(|b| c_a[c] > c_a[b]) {
                big = Some(c);
            }
        }
        if let Some(b) = big {
            let bl = labf(c_col[b].unwrap());
            let bc = c_col[b];
            for cc in c_col.iter_mut() {
                if let Some(c) = cc {
                    if d2(labf(*c), bl) <= 0.08 * 0.08 {
                        *cc = bc;
                    }
                }
            }
        }
    }
    // 뼈대(Zhang–Suen)
    let mut sk = m.clone();
    let mut pts: Vec<usize> = vec![];
    for y in by0..by1 {
        for x in bx0..bx1 {
            if sk[y * w + x] != 0 {
                pts.push(y * w + x);
            }
        }
    }
    let gsk = |sk: &[u8], x: i64, y: i64| {
        if x >= 0 && y >= 0 && x < w as i64 && y < h as i64 {
            sk[y as usize * w + x as usize]
        } else {
            0
        }
    };
    let mut changed = true;
    let mut it = 0;
    while changed && it < 200 {
        changed = false;
        it += 1;
        for pass in 0..2 {
            let mut del = vec![];
            for &i in &pts {
                if sk[i] == 0 {
                    continue;
                }
                let (x, y) = ((i % w) as i64, (i / w) as i64);
                let p2 = gsk(&sk, x, y - 1);
                let p3 = gsk(&sk, x + 1, y - 1);
                let p4 = gsk(&sk, x + 1, y);
                let p5 = gsk(&sk, x + 1, y + 1);
                let p6 = gsk(&sk, x, y + 1);
                let p7 = gsk(&sk, x - 1, y + 1);
                let p8 = gsk(&sk, x - 1, y);
                let p9 = gsk(&sk, x - 1, y - 1);
                if zs_del(pass, [p2, p3, p4, p5, p6, p7, p8, p9]) {
                    del.push(i);
                }
            }
            for &i in &del {
                sk[i] = 0;
            }
            if !del.is_empty() {
                changed = true;
            }
        }
        pts.retain(|&i| sk[i] != 0);
    }
    // 잔가지 다듬기
    {
        let np = ((k * 0.6).round() as usize).max(2);
        let nb = |sk: &[u8], i: usize| {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            let mut r = vec![];
            for dy in -1..=1i64 {
                for dx in -1..=1i64 {
                    if (dx != 0 || dy != 0) && gsk(sk, x + dx, y + dy) != 0 {
                        r.push(((y + dy) as usize) * w + (x + dx) as usize);
                    }
                }
            }
            r
        };
        for &e in &pts.clone() {
            if sk[e] == 0 || nb(&sk, e).len() != 1 {
                continue;
            }
            let mut path = vec![e];
            let mut cur = e;
            let mut prev = usize::MAX;
            let mut junc = false;
            while path.len() <= np {
                let ncur = nb(&sk, cur);
                let nn: Vec<usize> = ncur.iter().copied().filter(|&j| j != prev && !path.contains(&j)).collect();
                if ncur.len() >= 3 && cur != e {
                    junc = true;
                    path.pop();
                    break;
                }
                if nn.len() != 1 {
                    if nn.len() > 1 {
                        junc = true;
                        path.pop();
                    }
                    break;
                }
                prev = cur;
                cur = nn[0];
                path.push(cur);
            }
            if junc {
                for i in path {
                    sk[i] = 0;
                }
            }
        }
        pts.retain(|&i| sk[i] != 0);
    }
    {
        let mut ws: Vec<f64> = pts.iter().map(|&i| dt[i] * 2.0).collect();
        ws.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let on = !ws.is_empty() && ws[ws.len() >> 1] >= k * 0.8;
        if !on {
            return false;
        }
    }
    // 어두운 면 안 작은 밝은 구멍
    let mut ho = vec![false; wh];
    {
        let mut seen = vec![false; wh];
        let max_a = 8.0 * k * k;
        for y in by0..by1 {
            for x in bx0..bx1 {
                let i0 = y * w + x;
                if seen[i0] || m[i0] != 0 || !opq(i0) {
                    continue;
                }
                let mut st = vec![i0];
                let mut px = vec![];
                seen[i0] = true;
                let mut open = false;
                while let Some(i) = st.pop() {
                    px.push(i);
                    let (ix, iy) = ((i % w) as i64, (i / w) as i64);
                    for (xx, yy) in [(ix - 1, iy), (ix + 1, iy), (ix, iy - 1), (ix, iy + 1)] {
                        if xx < bx0 as i64 || yy < by0 as i64 || xx >= bx1 as i64 || yy >= by1 as i64 {
                            open = true;
                            continue;
                        }
                        let j = yy as usize * w + xx as usize;
                        if m[j] != 0 || seen[j] {
                            continue;
                        }
                        if !opq(j) {
                            open = true;
                            continue;
                        }
                        seen[j] = true;
                        st.push(j);
                    }
                }
                if !open && px.len() as f64 <= max_a {
                    for i in px {
                        ho[i] = true;
                    }
                }
            }
        }
    }
    // 선 둘레 2px 번진 회색
    let mut hl = vec![false; wh];
    for y in by0..by1 {
        for x in bx0..bx1 {
            if m[y * w + x] == 0 {
                continue;
            }
            for yy in y.saturating_sub(2)..=(y + 2).min(h - 1) {
                for xx in x.saturating_sub(2)..=(x + 2).min(w - 1) {
                    hl[yy * w + xx] = true;
                }
            }
        }
    }
    let c = n * n;
    let mut dcol: Vec<Option<[f64; 3]>> = vec![None; c];
    let mut weak = vec![false; c];
    let mut line = vec![false; c];
    let mut thick = vec![false; c];
    let mut hole = vec![false; c];
    let mut lc = vec![-1i32; c];
    let mut fill: Vec<Option<[f64; 3]>> = vec![None; c];
    let o = &mut g.o;
    for cy in 0..n {
        for cx in 0..n {
            let sx = bb.x0 as f64 + (cx as f64 - ox) * k;
            let sy = bb.y0 as f64 + (cy as f64 - oy) * k;
            let (ax0, ax1, x0, x1) = cell_span(sx, k, w);
            let (ay0, ay1, y0, y1) = cell_span(sy, k, h);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let tot = ((ax1 - ax0) * (ay1 - ay0)) as f64;
            let (mut db, mut b, mut b2, mut hb) = (Bins::new(), Bins::new(), Bins::new(), Bins::new());
            let mut cv: Vec<(i32, usize)> = vec![];
            let (mut opc, mut dk, mut mx, mut hn) = (0f64, 0f64, 0f64, 0f64);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = y * w + x;
                    if !opq(i) {
                        continue;
                    }
                    opc += 1.0;
                    let q = i * 4;
                    if m[i] != 0 {
                        dk += 1.0;
                        add_bin(&mut db, d[q], d[q + 1], d[q + 2]);
                        mx = mx.max(dt[i]);
                        match cv.iter_mut().find(|e| e.0 == comp[i]) {
                            Some(e) => e.1 += 1,
                            None => cv.push((comp[i], 1)),
                        }
                    } else {
                        add_bin(if hl[i] { &mut b2 } else { &mut b }, d[q], d[q + 1], d[q + 2]);
                        if ho[i] {
                            hn += 1.0;
                            add_bin(&mut hb, d[q], d[q + 1], d[q + 2]);
                        }
                    }
                }
            }
            let ci = cy * n + cx;
            let (mut bc, mut bn) = (-1i32, 0usize);
            for (cc, nn) in cv {
                if nn > bn {
                    bn = nn;
                    bc = cc;
                }
            }
            lc[ci] = bc;
            dcol[ci] = mode_of(&db);
            if opc == 0.0 || opc / tot * 100.0 < s.thr as f64 {
                continue;
            }
            if hn >= tot * 0.4 {
                hole[ci] = true;
                fill[ci] = mode_of(&hb);
            } else {
                fill[ci] = mode_of(&b);
                if fill[ci].is_none() {
                    fill[ci] = mode_of(&b2);
                    if fill[ci].is_some() {
                        weak[ci] = true;
                    }
                }
            }
            if !hole[ci] && dk >= opc * 0.5 && mx >= k * 0.9 {
                thick[ci] = true;
            }
            if !hole[ci] && bc >= 0 && (c_a[bc as usize] as f64) < 3.0 * k * k && bn as f64 >= tot * 0.3 {
                thick[ci] = true;
            }
            if fill[ci].is_none() && !thick[ci] {
                thick[ci] = bc >= 0;
                if !thick[ci] {
                    continue;
                }
            }
            if thick[ci] {
                line[ci] = true;
            }
            o[ci * 4 + 3] = 255;
        }
    }
    let cell_of = |x: usize, y: usize| -> Option<usize> {
        let cx = ((x as f64 - bb.x0 as f64) / k + ox + 1e-6).floor() as i64;
        let cy = ((y as f64 - bb.y0 as f64) / k + oy + 1e-6).floor() as i64;
        (cx >= 0 && cy >= 0 && cx < n as i64 && cy < n as i64).then(|| cy as usize * n + cx as usize)
    };
    for &i in &pts {
        if sk[i] == 0 {
            continue;
        }
        let Some(ci) = cell_of(i % w, i / w) else { continue };
        if hole[ci] {
            continue;
        }
        line[ci] = true;
        if lc[ci] < 0 {
            lc[ci] = comp[i];
        }
        o[ci * 4 + 3] = 255;
    }
    // ㄱ자 계단 빼기
    let lget =
        |line: &[bool], x: i64, y: i64| (x >= 0 && y >= 0 && x < n as i64 && y < n as i64 && line[y as usize * n + x as usize]) as u8;
    for y in 0..n as i64 {
        for x in 0..n as i64 {
            let i = y as usize * n + x as usize;
            if !line[i] || thick[i] || fill[i].is_none() {
                continue;
            }
            let (l, r, u, dn) = (
                lget(&line, x - 1, y),
                lget(&line, x + 1, y),
                lget(&line, x, y - 1),
                lget(&line, x, y + 1),
            );
            let n8 = l
                + r
                + u
                + dn
                + lget(&line, x - 1, y - 1)
                + lget(&line, x + 1, y - 1)
                + lget(&line, x - 1, y + 1)
                + lget(&line, x + 1, y + 1);
            if n8 == 2 && l + r == 1 && u + dn == 1 {
                line[i] = false;
            }
        }
    }
    // 번진 회색만 있는 칸
    for pass in 0..3 {
        for i in 0..c {
            if !weak[i] || line[i] || o[i * 4 + 3] == 0 {
                continue;
            }
            let (x, y) = ((i % n) as i64, (i / n) as i64);
            let mut cnt: HashMap<[i32; 3], usize> = HashMap::new();
            let mut tr = 0;
            let mut best: Option<[f64; 3]> = None;
            let mut bn = 0;
            for (xx, yy) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if xx < 0 || yy < 0 || xx >= n as i64 || yy >= n as i64 {
                    tr += 1;
                    continue;
                }
                let j = yy as usize * n + xx as usize;
                if o[j * 4 + 3] == 0 {
                    tr += 1;
                    continue;
                }
                let Some(fj) = fill[j] else { continue };
                if line[j] || weak[j] {
                    continue;
                }
                let kk = [fj[0].round() as i32, fj[1].round() as i32, fj[2].round() as i32];
                let v = cnt.entry(kk).or_default();
                *v += 1;
                if *v > bn {
                    bn = *v;
                    best = Some(fj);
                }
            }
            if let Some(b) = best {
                fill[i] = Some(b);
                weak[i] = false;
            } else if tr > 0 && pass == 2 {
                o[i * 4 + 3] = 0;
                weak[i] = false;
            }
        }
    }
    // 선 색 합치기
    {
        let mut cnt: HashMap<[i32; 3], (usize, [f64; 3], usize)> = HashMap::new();
        for i in 0..c {
            if !line[i] {
                continue;
            }
            if dcol[i].is_none() {
                dcol[i] = if lc[i] >= 0 { c_col[lc[i] as usize] } else { None };
            }
            let Some(cc) = dcol[i] else { continue };
            let kk = [(cc[0] as i32) >> 3, (cc[1] as i32) >> 3, (cc[2] as i32) >> 3];
            let order = cnt.len();
            let e = cnt.entry(kk).or_insert((0, cc, order));
            e.0 += 1;
        }
        let top = cnt.values().fold(None::<(usize, [f64; 3], usize)>, |b, e| match b {
            Some(bb_) if bb_.0 > e.0 || (bb_.0 == e.0 && bb_.2 < e.2) => Some(bb_),
            _ => Some(*e),
        });
        if let Some((_, tc, _)) = top {
            let tl = labf(tc);
            let gray = |l: [f64; 3]| l[1].hypot(l[2]) < 0.04;
            let tg = gray(tl) && luma(tc) < 90.0;
            for i in 0..c {
                let Some(cc) = dcol[i] else { continue };
                if !line[i] {
                    continue;
                }
                let l = labf(cc);
                if d2(l, tl) <= 0.08 * 0.08 || (tg && gray(l) && luma(cc) < 90.0) {
                    dcol[i] = Some(tc);
                }
            }
        }
    }
    for i in 0..c {
        if o[i * 4 + 3] == 0 {
            continue;
        }
        let cc = if line[i] && dcol[i].is_some() { dcol[i] } else { fill[i] };
        match cc {
            None => o[i * 4 + 3] = 0,
            Some(cc) => put(o, i, cc),
        }
    }
    true
}

/// Zhang–Suen 한 칸을 지울지
fn zs_del(pass: usize, p: [u8; 8]) -> bool {
    let [p2, p3, p4, p5, p6, p7, p8, p9] = p;
    let b: u8 = p.iter().sum();
    if !(2..=6).contains(&b) {
        return false;
    }
    let sq = [p2, p3, p4, p5, p6, p7, p8, p9, p2];
    let a = (0..8).filter(|&t| sq[t] == 0 && sq[t + 1] != 0).count();
    if a != 1 {
        return false;
    }
    let keep = if pass == 0 {
        (p2 != 0 && p4 != 0 && p6 != 0) || (p4 != 0 && p6 != 0 && p8 != 0)
    } else {
        (p2 != 0 && p4 != 0 && p8 != 0) || (p2 != 0 && p6 != 0 && p8 != 0)
    };
    !keep
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

pub fn pixel_scale(d: &[u8], w: usize, bb: &BBox) -> usize {
    let key = |i: usize| {
        if d[i + 3] < 128 {
            -1i64
        } else {
            ((d[i] as i64) << 16) | ((d[i + 1] as i64) << 8) | d[i + 2] as i64
        }
    };
    let mut g = 0;
    for y in bb.y0..bb.y1 {
        let mut run = 1;
        for x in bb.x0 + 1..=bb.x1 {
            if x < bb.x1 && key((y * w + x) * 4) == key((y * w + x - 1) * 4) {
                run += 1;
            } else {
                g = gcd(g, run);
                if g == 1 {
                    return 1;
                }
                run = 1;
            }
        }
    }
    for x in bb.x0..bb.x1 {
        let mut run = 1;
        for y in bb.y0 + 1..=bb.y1 {
            if y < bb.y1 && key((y * w + x) * 4) == key(((y - 1) * w + x) * 4) {
                run += 1;
            } else {
                g = gcd(g, run);
                if g == 1 {
                    return 1;
                }
                run = 1;
            }
        }
    }
    g.max(1)
}

pub fn raw_fit(s: &ConvSettings, d: &[u8], w: usize, h: usize, bb: &BBox, g: &mut Grid) -> RawInfo {
    let n = g.n;
    let f = pixel_scale(d, w, bb);
    let cw = (bb.x1 - bb.x0).div_ceil(f);
    let ch = (bb.y1 - bb.y0).div_ceil(f);
    let p0 = pad_n(s, n);
    let mx = cw.max(ch);
    let p = if mx + 2 * p0 > n && mx <= n { (n - mx) / 2 } else { p0 };
    let inner = (n as f64 - 2.0 * p as f64).max(1.0);
    let k = (mx as f64 / inner).max(1.0);
    let tw = ((cw as f64 / k).round() as usize).min(n);
    let th = ((ch as f64 / k).round() as usize).min(n);
    let ox = (n - tw) / 2;
    let oy = if s.align == "bottom" {
        n.saturating_sub(p + th)
    } else {
        (n - th) / 2
    };
    for ty in 0..th {
        for tx in 0..tw {
            let lx = (((tx as f64 + 0.5) * k).floor() as usize).min(cw - 1);
            let ly = (((ty as f64 + 0.5) * k).floor() as usize).min(ch - 1);
            let sx = (bb.x0 + lx * f + (f >> 1)).min(w - 1);
            let sy = (bb.y0 + ly * f + (f >> 1)).min(h - 1);
            let i = (sy * w + sx) * 4;
            if d[i + 3] < 128 {
                continue;
            }
            let o = (oy + ty) * n + ox + tx;
            g.o[o * 4..o * 4 + 3].copy_from_slice(&d[i..i + 3]);
            g.o[o * 4 + 3] = 255;
        }
    }
    RawInfo {
        f,
        cw,
        ch,
        shrunk: k > 1.0,
        tight: p < p0,
    }
}

/// 원본이 (W×H)를 f배로 키운 도트인지. 맞으면 f, 아니면 0.
pub fn exact_f(p: &Src, w: usize, h: usize) -> usize {
    if p.w == w && p.h == h {
        return 1;
    }
    if w == 0 || h == 0 || !p.w.is_multiple_of(w) || !p.h.is_multiple_of(h) || p.w / w != p.h / h {
        return 0;
    }
    let f = p.w / w;
    let d = &p.data;
    for y in (0..p.h).step_by(f) {
        for x in (0..p.w).step_by(f) {
            let o = (y * p.w + x) * 4;
            for dy in 0..f {
                for dx in 0..f {
                    let q = ((y + dy) * p.w + x + dx) * 4;
                    if d[q..q + 4] != d[o..o + 4] {
                        return 0;
                    }
                }
            }
        }
    }
    f
}

pub fn dot_f(p: &Src) -> usize {
    for f in (2..=8).rev() {
        if !p.w.is_multiple_of(f) || !p.h.is_multiple_of(f) {
            continue;
        }
        if exact_f(p, p.w / f, p.h / f) > 0 {
            return f;
        }
    }
    1
}

/// 그대로 옮기기(1:1). 쓸 영역(cw×ch) 기준.
pub fn exact_copy(s: &ConvSettings, p: &Src, cw: usize, ch: usize, g: &mut Grid) -> usize {
    let n = g.n;
    let mut f = exact_f(p, cw, ch);
    let (mut ox, mut oy, mut pw, mut ph) = (0i64, 0i64, cw, ch);
    if f == 0 {
        if !s.ex_place {
            return 0;
        }
        f = dot_f(p);
        pw = p.w / f;
        ph = p.h / f;
        ox = ((cw as f64 - pw as f64) * s.ex_a[0] as f64 / 2.0).round() as i64;
        oy = ((ch as f64 - ph as f64) * s.ex_a[1] as f64 / 2.0).round() as i64;
    }
    for y in 0..ph {
        for x in 0..pw {
            let (xx, yy) = (x as i64 + ox, y as i64 + oy);
            if xx < 0 || yy < 0 || xx >= cw as i64 || yy >= ch as i64 {
                continue;
            }
            let q = (y * f * p.w + x * f) * 4;
            let o = (yy as usize * n + xx as usize) * 4;
            g.o[o..o + 4].copy_from_slice(&p.data[q..q + 4]);
        }
    }
    f
}

pub fn adjust(s: &ConvSettings, o: &mut [u8]) {
    let k = 1.0 + s.con as f64 / 100.0;
    let sa = 1.0 + s.sat as f64 / 100.0;
    let br = s.bri as f64 * 2.55;
    for p in (0..o.len()).step_by(4) {
        if o[p + 3] == 0 {
            continue;
        }
        let r = (o[p] as f64 - 128.0) * k + 128.0 + br;
        let g = (o[p + 1] as f64 - 128.0) * k + 128.0 + br;
        let b = (o[p + 2] as f64 - 128.0) * k + 128.0 + br;
        let l = 0.299 * r + 0.587 * g + 0.114 * b;
        o[p] = u8c(l + (r - l) * sa);
        o[p + 1] = u8c(l + (g - l) * sa);
        o[p + 2] = u8c(l + (b - l) * sa);
    }
}

/// OKLab k-평균(많이 쓴 색부터 멀리 떨어진 색을 씨앗으로)
pub fn kmeans(u: &[(u32, usize)], k: usize) -> Vec<[f64; 3]> {
    struct P {
        c: [f64; 3],
        n: f64,
        l: [f64; 3],
    }
    let pts: Vec<P> = u
        .iter()
        .map(|&(key, n)| {
            let c = [(key >> 16 & 255) as f64, (key >> 8 & 255) as f64, (key & 255) as f64];
            P {
                c,
                n: n as f64,
                l: labf(c),
            }
        })
        .collect();
    let k = k.min(pts.len());
    if k == 0 {
        return vec![];
    }
    let first = pts.iter().enumerate().fold(0, |a, (i, p)| if p.n > pts[a].n { i } else { a });
    let mut cen = vec![pts[first].l];
    let mut md: Vec<f64> = pts.iter().map(|p| d2(p.l, pts[first].l)).collect();
    while cen.len() < k {
        let (mut bi, mut bv) = (0, -1.0);
        for (i, p) in pts.iter().enumerate() {
            let v = md[i] * p.n.sqrt();
            if v > bv {
                bv = v;
                bi = i;
            }
        }
        let l = pts[bi].l;
        cen.push(l);
        for (i, p) in pts.iter().enumerate() {
            md[i] = md[i].min(d2(p.l, l));
        }
    }
    let mut asg = vec![0usize; pts.len()];
    for _ in 0..12 {
        for (i, p) in pts.iter().enumerate() {
            let (mut bd, mut bj) = (1e9, 0);
            for (j, c) in cen.iter().enumerate() {
                let dd = d2(p.l, *c);
                if dd < bd {
                    bd = dd;
                    bj = j;
                }
            }
            asg[i] = bj;
        }
        let mut acc = vec![[0f64; 4]; cen.len()];
        for (i, p) in pts.iter().enumerate() {
            let a = &mut acc[asg[i]];
            a[0] += p.l[0] * p.n;
            a[1] += p.l[1] * p.n;
            a[2] += p.l[2] * p.n;
            a[3] += p.n;
        }
        for (j, a) in acc.iter().enumerate() {
            if a[3] > 0.0 {
                cen[j] = [a[0] / a[3], a[1] / a[3], a[2] / a[3]];
            }
        }
    }
    let mut rgb = vec![[0f64; 4]; cen.len()];
    for (i, p) in pts.iter().enumerate() {
        let a = &mut rgb[asg[i]];
        a[0] += p.c[0] * p.n;
        a[1] += p.c[1] * p.n;
        a[2] += p.c[2] * p.n;
        a[3] += p.n;
    }
    rgb.iter()
        .filter(|a| a[3] > 0.0)
        .map(|a| [(a[0] / a[3]).round(), (a[1] / a[3]).round(), (a[2] / a[3]).round()])
        .collect()
}

pub fn quantize(s: &ConvSettings, o: &mut [u8]) {
    if s.pal == "none" {
        return;
    }
    let cells = o.len() / 4;
    let idx: Vec<usize> = (0..cells).filter(|&i| o[i * 4 + 3] != 0).collect();
    if idx.is_empty() {
        return;
    }
    let key = |o: &[u8], i: usize| ((o[i * 4] as u32) << 16) | ((o[i * 4 + 1] as u32) << 8) | o[i * 4 + 2] as u32;
    let (pal, out_p): (Vec<[f64; 3]>, Vec<[f64; 3]>) = if s.pal == "auto" || s.pal == "mono" {
        let mut u: HashMap<u32, usize> = HashMap::new();
        let mut order = vec![];
        for &i in &idx {
            let kk = key(o, i);
            let e = u.entry(kk).or_insert_with(|| {
                order.push(kk);
                0
            });
            *e += 1;
        }
        let uu: Vec<(u32, usize)> = order.iter().map(|k| (*k, u[k])).collect();
        let mut pal = kmeans(&uu, if s.pal == "mono" { 2 } else { s.k.max(1) });
        if s.pal == "mono" {
            pal.sort_by(|a, b| luma(*a).partial_cmp(&luma(*b)).unwrap());
            let out = if pal.len() > 1 { vec![INK, PAPER] } else { vec![INK] };
            (pal, out)
        } else {
            (pal.clone(), pal)
        }
    } else {
        let p: Vec<[f64; 3]> = preset_pal(&s.pal).unwrap_or(&[]).iter().map(|h| hexf(h)).collect();
        (p.clone(), p)
    };
    if pal.is_empty() {
        return;
    }
    let labs: Vec<[f64; 3]> = pal.iter().map(|c| labf(*c)).collect();
    let mut cache: HashMap<u32, usize> = HashMap::new();
    for &i in &idx {
        let kk = key(o, i);
        let j = *cache.entry(kk).or_insert_with(|| {
            let l = labf(getc(o, i));
            let (mut bd, mut j) = (1e9, 0);
            for (q, lq) in labs.iter().enumerate() {
                let dd = d2(l, *lq);
                if dd < bd {
                    bd = dd;
                    j = q;
                }
            }
            j
        });
        put(o, i, out_p[j]);
    }
}

fn opn(o: &[u8], n: usize, x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && x < n as i64 && y < n as i64 && o[(y as usize * n + x as usize) * 4 + 3] > 0
}

/// 혼자 떨어진 점 지우기
pub fn clean_up(o: &mut [u8], n: usize) {
    let mut rm = vec![];
    for y in 0..n as i64 {
        for x in 0..n as i64 {
            if !opn(o, n, x, y) {
                continue;
            }
            let mut nb = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if (dx != 0 || dy != 0) && opn(o, n, x + dx, y + dy) {
                        nb += 1;
                    }
                }
            }
            if nb == 0 {
                rm.push(y as usize * n + x as usize);
            }
        }
    }
    for i in rm {
        o[i * 4 + 3] = 0;
    }
}

pub fn darkest(o: &[u8]) -> [f64; 3] {
    let mut b = None;
    let mut bl = 1e9;
    for p in (0..o.len()).step_by(4) {
        if o[p + 3] == 0 {
            continue;
        }
        let c = [o[p] as f64, o[p + 1] as f64, o[p + 2] as f64];
        let l = luma(c);
        if l < bl {
            bl = l;
            b = Some(c);
        }
    }
    b.unwrap_or([0.0; 3])
}

/// 옆 색을 어둡게(OKLab)
pub fn shade_of(s: &ConvSettings, c: [f64; 3]) -> [f64; 3] {
    let [l, a, b] = labf(c);
    let cc = a.hypot(b);
    let dd = if s.ol_dark > 0 { s.ol_dark } else { 4 } as f64;
    let nl = l * (1.0 - 0.12 * dd);
    let mut h = b.atan2(a);
    let nc = cc * (nl / l.max(0.05)).max(0.0).sqrt() * s.ol_sat as f64 / 100.0;
    if s.ol_hue != "none" && cc > 0.02 {
        let tg: f64 = if s.ol_hue == "warm" { 0.6 } else { 4.6 };
        let dh = (tg - h).sin().atan2((tg - h).cos());
        h += dh.signum() * dh.abs().min(0.05 * dd);
    }
    lab_fit64(nl, nc, h)
}

fn ol_color(s: &ConvSettings, o: &[u8]) -> [f64; 3] {
    if s.ol_auto {
        darkest(o)
    } else {
        hexf(&s.ol_color)
    }
}

/// 외곽선 넣기. 넣은 칸 지도를 돌려줘요.
pub fn outline(s: &ConvSettings, o: &mut [u8], n: usize) -> Option<Vec<bool>> {
    if s.outline == "none" {
        return None;
    }
    let one = ol_color(s, o);
    let shade = s.ol_tone == "shade";
    let d8 = s.ol_corner == 8;
    let mut added = vec![false; n * n];
    let mut cache: HashMap<[u8; 3], [f64; 3]> = HashMap::new();
    let d4: &[(i64, i64)] = &[(-1, 0), (1, 0), (0, -1), (0, 1)];
    let d8v: &[(i64, i64)] = &[(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
    let dirs = if d8 { d8v } else { d4 };
    for _pass in 0..(if s.ol_w == 2 { 2 } else { 1 }) {
        let src = o.to_vec();
        let a: Vec<bool> = (0..n * n)
            .map(|i| src[i * 4 + 3] != 0 && !(s.outline == "inner" && added[i]))
            .collect();
        let at = |x: i64, y: i64| x >= 0 && y >= 0 && x < n as i64 && y < n as i64 && a[y as usize * n + x as usize];
        for y in 0..n as i64 {
            for x in 0..n as i64 {
                let i = y as usize * n + x as usize;
                let mut col = None;
                if s.outline == "outer" {
                    if src[i * 4 + 3] != 0 {
                        continue;
                    }
                    for &(dx, dy) in dirs {
                        if at(x + dx, y + dy) {
                            let j = (y + dy) as usize * n + (x + dx) as usize;
                            let cj = getc(&src, j);
                            col = Some(if !shade {
                                one
                            } else if added[j] {
                                cj
                            } else {
                                let kk = [cj[0] as u8, cj[1] as u8, cj[2] as u8];
                                *cache.entry(kk).or_insert_with(|| shade_of(s, cj))
                            });
                            break;
                        }
                    }
                } else {
                    if !a[i] || !dirs.iter().any(|&(dx, dy)| !at(x + dx, y + dy)) {
                        continue;
                    }
                    col = Some(if shade {
                        let ci = getc(&src, i);
                        let kk = [ci[0] as u8, ci[1] as u8, ci[2] as u8];
                        *cache.entry(kk).or_insert_with(|| shade_of(s, ci))
                    } else {
                        one
                    });
                }
                if let Some(c) = col {
                    put(o, i, c);
                    o[i * 4 + 3] = 255;
                    added[i] = true;
                }
            }
        }
    }
    Some(added)
}

/// 선 다듬기. m = 선 칸 지도. thin: 두 겹 선 한 줄로, jag: ㄱ자 계단 빼기. 바뀐 칸 수.
pub fn tidy_lines(o: &mut [u8], n: usize, m: &mut [u8], thin: bool, jag: bool) -> usize {
    let a0 = o.to_vec();
    let mg = |m: &[u8], x: i64, y: i64| {
        if x >= 0 && y >= 0 && x < n as i64 && y < n as i64 {
            m[y as usize * n + x as usize]
        } else {
            0
        }
    };
    let mut keep = vec![false; n * n];
    for y in 1..n.saturating_sub(1) as i64 {
        for x in 1..n.saturating_sub(1) as i64 {
            let mut full = true;
            'o: for dy in -1..=1 {
                for dx in -1..=1 {
                    if mg(m, x + dx, y + dy) == 0 {
                        full = false;
                        break 'o;
                    }
                }
            }
            if full {
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        keep[(y + dy) as usize * n + (x + dx) as usize] = true;
                    }
                }
            }
        }
    }
    {
        let mut seen = vec![false; n * n];
        let s = sc(n);
        for i0 in 0..n * n {
            if m[i0] == 0 || seen[i0] {
                continue;
            }
            let mut st = vec![i0];
            let mut cs = vec![];
            seen[i0] = true;
            let (mut x0, mut y0, mut x1, mut y1) = (n, n, 0, 0);
            while let Some(i) = st.pop() {
                cs.push(i);
                let (x, y) = (i % n, i / n);
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
                for dy in -1..=1i64 {
                    for dx in -1..=1i64 {
                        let (xx, yy) = (x as i64 + dx, y as i64 + dy);
                        if xx < 0 || yy < 0 || xx >= n as i64 || yy >= n as i64 {
                            continue;
                        }
                        let j = yy as usize * n + xx as usize;
                        if m[j] != 0 && !seen[j] {
                            seen[j] = true;
                            st.push(j);
                        }
                    }
                }
            }
            if cs.len() < 8 * s || (x1 - x0).max(y1 - y0) + 1 < 5 * s {
                for i in cs {
                    keep[i] = true;
                }
            }
        }
    }
    let mut rm = vec![];
    if thin {
        let mut ch = true;
        let mut it = 0;
        while ch && it < 20 {
            ch = false;
            it += 1;
            for pass in 0..2 {
                let mut del = vec![];
                for y in 0..n as i64 {
                    for x in 0..n as i64 {
                        let i = y as usize * n + x as usize;
                        if m[i] == 0 || keep[i] {
                            continue;
                        }
                        let p = [
                            mg(m, x, y - 1),
                            mg(m, x + 1, y - 1),
                            mg(m, x + 1, y),
                            mg(m, x + 1, y + 1),
                            mg(m, x, y + 1),
                            mg(m, x - 1, y + 1),
                            mg(m, x - 1, y),
                            mg(m, x - 1, y - 1),
                        ];
                        if zs_del(pass, p) {
                            del.push(i);
                        }
                    }
                }
                for &i in &del {
                    m[i] = 0;
                    rm.push(i);
                }
                if !del.is_empty() {
                    ch = true;
                }
            }
        }
    }
    if jag {
        for y in 0..n as i64 {
            for x in 0..n as i64 {
                let i = y as usize * n + x as usize;
                if m[i] == 0 || keep[i] {
                    continue;
                }
                let (l, r, u, d) = (mg(m, x - 1, y), mg(m, x + 1, y), mg(m, x, y - 1), mg(m, x, y + 1));
                let n8 = l + r + u + d + mg(m, x - 1, y - 1) + mg(m, x + 1, y - 1) + mg(m, x - 1, y + 1) + mg(m, x + 1, y + 1);
                if n8 == 2 && l + r == 1 && u + d == 1 {
                    m[i] = 0;
                    rm.push(i);
                }
            }
        }
    }
    let total = rm.len();
    let mut pend: std::collections::HashSet<usize> = rm.iter().copied().collect();
    let mut left = rm;
    let mut pass = 0;
    while pass < 4 && !left.is_empty() {
        pass += 1;
        let mut next = vec![];
        for &i in &left {
            let (x, y) = ((i % n) as i64, (i / n) as i64);
            // None = 투명
            let mut cnt: Vec<(Option<[u8; 3]>, usize)> = vec![];
            let mut best: Option<Option<[u8; 3]>> = None;
            let mut bn = 0;
            for (xx, yy) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                let kk: Option<[u8; 3]> = if xx < 0 || yy < 0 || xx >= n as i64 || yy >= n as i64 {
                    None
                } else {
                    let j = yy as usize * n + xx as usize;
                    if m[j] != 0 || pend.contains(&j) {
                        continue;
                    }
                    if o[j * 4 + 3] != 0 {
                        Some([o[j * 4], o[j * 4 + 1], o[j * 4 + 2]])
                    } else {
                        None
                    }
                };
                let v = match cnt.iter_mut().find(|e| e.0 == kk) {
                    Some(e) => {
                        e.1 += 1;
                        e.1
                    }
                    None => {
                        cnt.push((kk, 1));
                        1
                    }
                };
                if v > bn || (v == bn && best == Some(None)) {
                    bn = v;
                    best = Some(kk);
                }
            }
            match best {
                None => next.push(i),
                Some(None) => {
                    o[i * 4 + 3] = 0;
                    pend.remove(&i);
                }
                Some(Some(c)) => {
                    o[i * 4..i * 4 + 3].copy_from_slice(&c);
                    o[i * 4 + 3] = 255;
                    pend.remove(&i);
                }
            }
        }
        left = next;
    }
    for &i in &left {
        o[i * 4..i * 4 + 4].copy_from_slice(&a0[i * 4..i * 4 + 4]);
    }
    total - left.len()
}

/// 선 칸 지도: 선 색(lc)과 RGB 거리 50 안
pub fn line_mask(o: &[u8], n: usize, lc: [f64; 3], in_s: Option<&dyn Fn(usize) -> bool>) -> Vec<u8> {
    (0..n * n)
        .map(|i| {
            let q = i * 4;
            (o[q + 3] != 0 && in_s.is_none_or(|f| f(i)) && d2(getc(o, i), lc) <= 2500.0) as u8
        })
        .collect()
}

/// 외곽 정리: color = 튀는 색, spike = 삐죽 점. 바뀐 칸 수.
pub fn edge_tidy(o: &mut [u8], n: usize, color: bool, spike: bool, in_s: Option<&dyn Fn(usize) -> bool>) -> usize {
    let ok = |i: usize| in_s.is_none_or(|f| f(i));
    let mut cnt_n = 0;
    let edge = |a: &[u8], x: i64, y: i64| {
        opn(a, n, x, y) && (!opn(a, n, x - 1, y) || !opn(a, n, x + 1, y) || !opn(a, n, x, y - 1) || !opn(a, n, x, y + 1))
    };
    if spike {
        for _ in 0..2 {
            let a = o.to_vec();
            let mut rm = vec![];
            for y in 0..n as i64 {
                for x in 0..n as i64 {
                    let i = y as usize * n + x as usize;
                    if !ok(i) || !opn(&a, n, x, y) {
                        continue;
                    }
                    let k =
                        opn(&a, n, x - 1, y) as u8 + opn(&a, n, x + 1, y) as u8 + opn(&a, n, x, y - 1) as u8 + opn(&a, n, x, y + 1) as u8;
                    if k <= 1 {
                        rm.push(i);
                    }
                }
            }
            for &i in &rm {
                o[i * 4 + 3] = 0;
            }
            cnt_n += rm.len();
            if rm.is_empty() {
                break;
            }
        }
    }
    if color {
        let a = o.to_vec();
        let near = |p: usize, q: usize| {
            (a[p] as f64 - a[q] as f64).powi(2) + (a[p + 1] as f64 - a[q + 1] as f64).powi(2) + (a[p + 2] as f64 - a[q + 2] as f64).powi(2)
                <= 900.0
        };
        for y in 0..n as i64 {
            for x in 0..n as i64 {
                let i = y as usize * n + x as usize;
                let p = i * 4;
                if !ok(i) || !edge(&a, x, y) {
                    continue;
                }
                let mut nb = vec![];
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if (dx != 0 || dy != 0) && edge(&a, x + dx, y + dy) {
                            nb.push(((y + dy) as usize * n + (x + dx) as usize) * 4);
                        }
                    }
                }
                if nb.len() < 2 || nb.iter().any(|&q| near(p, q)) {
                    continue;
                }
                let mut cnt: Vec<([u8; 3], usize)> = vec![];
                let mut best = [0u8; 3];
                let mut bn = 0;
                for &q in &nb {
                    let kk = [a[q], a[q + 1], a[q + 2]];
                    let v = match cnt.iter_mut().find(|e| e.0 == kk) {
                        Some(e) => {
                            e.1 += 1;
                            e.1
                        }
                        None => {
                            cnt.push((kk, 1));
                            1
                        }
                    };
                    if v > bn {
                        bn = v;
                        best = kk;
                    }
                }
                o[p..p + 3].copy_from_slice(&best);
                cnt_n += 1;
            }
        }
    }
    cnt_n
}

/// 가장 어두운 색 강조
pub fn dark_emph(s: &ConvSettings, o: &mut [u8], n: usize) {
    let (mut lo, mut hi) = (1e9f64, -1f64);
    let mut l = vec![0f64; n * n];
    for i in 0..n * n {
        if o[i * 4 + 3] == 0 {
            continue;
        }
        l[i] = luma(getc(o, i));
        lo = lo.min(l[i]);
        hi = hi.max(l[i]);
    }
    if hi < 0.0 {
        return;
    }
    let th = lo + (hi - lo) * 0.2;
    let k = s.dark_boost as f64 / 100.0;
    let dk = |c: [f64; 3]| {
        if k == 0.0 {
            return c;
        }
        let [h, sa, li] = rgb2hsl(c);
        let r = hsl2rgb(h, (sa + 0.1 * k).clamp(0.0, 1.0), li * (1.0 - 0.85 * k));
        [r[0].round(), r[1].round(), r[2].round()]
    };
    let one = dk(darkest(o));
    for i in 0..n * n {
        if o[i * 4 + 3] == 0 || l[i] > th {
            continue;
        }
        let c = if s.dark_uni { one } else { dk(getc(o, i)) };
        put(o, i, c);
    }
}

/// 비슷한 색 합치기(많이 쓴 색부터 대표, OKLab 거리 merge/100). (전, 후) 색 수
pub fn merge_colors(o: &mut [u8], merge: i32) -> (usize, usize) {
    let mut cnt: HashMap<u32, usize> = HashMap::new();
    for p in (0..o.len()).step_by(4) {
        if o[p + 3] == 0 {
            continue;
        }
        *cnt.entry(((o[p] as u32) << 16) | ((o[p + 1] as u32) << 8) | o[p + 2] as u32)
            .or_default() += 1;
    }
    let mut cs: Vec<(u32, usize)> = cnt.into_iter().collect();
    cs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let th = (merge as f64 / 100.0).powi(2);
    let mut reps: Vec<(u32, [f64; 3])> = vec![];
    let mut to: HashMap<u32, u32> = HashMap::new();
    for (k, _) in &cs {
        let l = labf([(k >> 16 & 255) as f64, (k >> 8 & 255) as f64, (k & 255) as f64]);
        let mut best = None;
        let mut bd = th;
        for r in &reps {
            let dd = d2(l, r.1);
            if dd <= bd {
                bd = dd;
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
    for p in (0..o.len()).step_by(4) {
        if o[p + 3] == 0 {
            continue;
        }
        if let Some(t) = to.get(&(((o[p] as u32) << 16) | ((o[p + 1] as u32) << 8) | o[p + 2] as u32)) {
            o[p] = (t >> 16 & 255) as u8;
            o[p + 1] = (t >> 8 & 255) as u8;
            o[p + 2] = (t & 255) as u8;
        }
    }
    (cs.len(), reps.len())
}

pub fn finish_lines(s: &ConvSettings, o: &mut [u8], n: usize, info: &mut ConvInfo) {
    info.merge = None;
    if s.merge > 0 {
        info.merge = Some(merge_colors(o, s.merge));
    }
    if s.dark_uni || s.dark_boost > 0 {
        dark_emph(s, o, n);
    }
    if s.edge_col || s.spike {
        edge_tidy(o, n, s.edge_col, s.spike, None);
    }
    if s.ol_thin {
        let lc = ol_color(s, o);
        let mut m = line_mask(o, n, lc, None);
        tidy_lines(o, n, &mut m, true, false);
    }
}

/// 외곽선 칸(지금 보이는 그림 pic 기준). 칸 번호 → 색
pub fn outline_cells(s: &ConvSettings, pic: &[u8], n: usize) -> Vec<(usize, Px)> {
    let mut o = pic.to_vec();
    let Some(added) = outline(s, &mut o, n) else { return vec![] };
    if s.ol_jag {
        let lc = ol_color(s, &o);
        let mut m = line_mask(&o, n, lc, None);
        for i in 0..n * n {
            if added[i] {
                m[i] = 1;
            }
        }
        tidy_lines(&mut o, n, &mut m, false, true);
    }
    let mut out = vec![];
    for i in 0..n * n {
        if !added[i] {
            continue;
        }
        let p = i * 4;
        if o[p + 3] == 0 {
            continue;
        }
        if o[p..p + 3] == pic[p..p + 3] && pic[p + 3] != 0 {
            continue;
        }
        out.push((i, [o[p], o[p + 1], o[p + 2], 255]));
    }
    out
}

/// 정사각 칸(n×n) 전체에 변환. (cw, ch) = 쓸 영역(그대로 열기 기준)
fn convert_sq(s: &ConvSettings, src: &Src, n: usize, cw: usize, ch: usize, info: &mut ConvInfo) -> Grid {
    let mut g = Grid { n, o: vec![0; n * n * 4] };
    let mut d = src.data.clone();
    if s.bg {
        remove_bg(s, &mut d, src.w, src.h, info);
    }
    let bb = bbox(&d, src.w, src.h);
    let ex = if s.raw && s.exact && !s.raw_fx {
        exact_copy(s, src, cw, ch, &mut g)
    } else {
        0
    };
    info.exact = ex;
    if ex > 0 {
        if s.raw_clean {
            clean_up(&mut g.o, n);
        }
        finish_lines(s, &mut g.o, n, info);
    } else if let Some(bb) = bb {
        if s.raw {
            let ri = raw_fit(s, &d, src.w, src.h, &bb, &mut g);
            info.raw = Some(ri);
            if s.raw_fx {
                if ri.shrunk {
                    g.o.fill(0);
                    info.line_fit = s.method == "edge" && s.line_fix && line_fit(s, &d, src.w, src.h, &bb, &mut g);
                    if !info.line_fit {
                        downscale(s, &d, src.w, src.h, &bb, &mut g);
                    }
                }
                adjust(s, &mut g.o);
                quantize(s, &mut g.o);
            }
            if s.raw_clean {
                clean_up(&mut g.o, n);
            }
        } else {
            info.line_fit = s.method == "edge" && s.line_fix && line_fit(s, &d, src.w, src.h, &bb, &mut g);
            if !info.line_fit {
                downscale(s, &d, src.w, src.h, &bb, &mut g);
            }
            adjust(s, &mut g.o);
            quantize(s, &mut g.o);
            if s.clean {
                clean_up(&mut g.o, n);
            }
        }
        finish_lines(s, &mut g.o, n, info);
    } else {
        info.empty = true;
    }
    g
}

/// 캔버스(w×h)에 변환한 칸 색. 가로·세로가 다르면 들어가는 가장 큰 정사각으로 변환해 가운데(바닥 맞춤이면 아래)에 놓아요.
pub fn convert(s: &ConvSettings, src: &Src, w: usize, h: usize) -> (Vec<Px>, ConvInfo) {
    let mut info = ConvInfo::default();
    let nn = w.max(h);
    let mut out = vec![[0u8; 4]; w * h];
    if w == h || (s.raw && s.exact && !s.raw_fx) {
        let g = convert_sq(s, src, nn, w, h, &mut info);
        for y in 0..h {
            for x in 0..w {
                let q = (y * nn + x) * 4;
                out[y * w + x] = [g.o[q], g.o[q + 1], g.o[q + 2], g.o[q + 3]];
            }
        }
    } else {
        let mut n = nn;
        let mut g;
        let mut bbr: Option<(usize, usize, usize, usize)>;
        let mut tries = 0;
        loop {
            info = ConvInfo::default();
            g = convert_sq(s, src, n, n, n, &mut info);
            bbr = None;
            let (mut x0, mut y0, mut x1, mut y1) = (n, n, 0, 0);
            let mut any = false;
            for i in 0..n * n {
                if g.o[i * 4 + 3] != 0 {
                    any = true;
                    let (x, y) = (i % n, i / n);
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
            }
            if !any {
                break;
            }
            let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
            bbr = Some((x0, y0, bw, bh));
            tries += 1;
            if (bw <= w && bh <= h) || tries >= 5 {
                break;
            }
            let nn2 = ((n as f64 * (w as f64 / bw as f64).min(h as f64 / bh as f64)).floor() as usize).max(4);
            if nn2 >= n {
                break;
            }
            n = nn2;
        }
        if let Some((bx, by, bw, bh)) = bbr {
            let pad = pad_n(s, nn).min(h.saturating_sub(bh));
            let ox = (w as i64 - bw as i64).div_euclid(2);
            let oy = if s.align == "bottom" {
                (h as i64 - bh as i64 - pad as i64).max(0)
            } else {
                (h as i64 - bh as i64).div_euclid(2)
            };
            for y in 0..bh {
                for x in 0..bw {
                    let (xx, yy) = (ox + x as i64, oy + y as i64);
                    if xx < 0 || yy < 0 || xx >= w as i64 || yy >= h as i64 {
                        continue;
                    }
                    let q = ((by + y) * n + bx + x) * 4;
                    out[yy as usize * w + xx as usize] = [g.o[q], g.o[q + 1], g.o[q + 2], g.o[q + 3]];
                }
            }
        }
    }
    let mut set = std::collections::HashSet::new();
    for p in &out {
        if p[3] != 0 {
            set.insert(*p);
        }
    }
    info.colors = set.len();
    (out, info)
}

/// 원본 파일이 도트 그림처럼 보이는지(그림 부분 긴 변 ≤ 160) — 불러올 때 '그대로 쓰기'를 켜요.
pub fn looks_dot(src: &Src, s: &ConvSettings) -> bool {
    let mut d = src.data.clone();
    let mut info = ConvInfo::default();
    if s.bg {
        remove_bg(s, &mut d, src.w, src.h, &mut info);
    }
    bbox(&d, src.w, src.h).is_some_and(|b| (b.x1 - b.x0).max(b.y1 - b.y0) <= 160)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(w: usize, h: usize) -> Src {
        // 흰 바탕에 검은 테두리 빨간 원
        let mut data = vec![255u8; w * h * 4];
        let (cx, cy, r) = (w as f64 / 2.0, h as f64 / 2.0, w.min(h) as f64 * 0.35);
        for y in 0..h {
            for x in 0..w {
                let dd = ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt();
                let i = (y * w + x) * 4;
                if dd < r - 6.0 {
                    data[i..i + 3].copy_from_slice(&[220, 40, 40]);
                } else if dd < r {
                    data[i..i + 3].copy_from_slice(&[10, 10, 10]);
                }
            }
        }
        Src { w, h, data }
    }

    #[test]
    fn converts_blob_to_32() {
        let s = ConvSettings::default();
        let (out, info) = convert(&s, &blob(256, 256), 32, 32);
        assert!(!info.empty);
        let filled = out.iter().filter(|p| p[3] != 0).count();
        assert!(filled > 200 && filled < 1024, "{filled}");
        assert!(info.colors <= 12);
        // 배경은 지워져 모서리는 비어요
        assert_eq!(out[0][3], 0);
    }

    #[test]
    fn raw_keeps_pixels() {
        let mut s = ConvSettings::default();
        s.raw = true;
        // 4배로 키운 8×8 도트
        let mut data = vec![0u8; 32 * 32 * 4];
        for y in 0..32 {
            for x in 0..32 {
                let i = (y * 32 + x) * 4;
                let on = ((x / 4) + (y / 4)) % 2 == 0;
                data[i..i + 4].copy_from_slice(if on { &[200, 0, 0, 255] } else { &[0, 0, 200, 255] });
            }
        }
        let src = Src { w: 32, h: 32, data };
        s.bg = false;
        let (_, info) = convert(&s, &src, 16, 16);
        assert_eq!(info.raw.unwrap().f, 4);
    }

    #[test]
    fn rect_canvas() {
        let s = ConvSettings::default();
        let (out, _) = convert(&s, &blob(200, 120), 48, 24);
        assert_eq!(out.len(), 48 * 24);
        assert!(out.iter().any(|p| p[3] != 0));
    }

    #[test]
    fn outline_outer() {
        let mut s = ConvSettings::default();
        s.outline = "outer".into();
        let n = 5;
        let mut o = vec![0u8; n * n * 4];
        o[(2 * n + 2) * 4..(2 * n + 2) * 4 + 4].copy_from_slice(&[100, 100, 100, 255]);
        let cells = outline_cells(&s, &o, n);
        assert_eq!(cells.len(), 4);
    }

    #[test]
    fn merge_reduces() {
        let mut o = vec![10, 10, 10, 255, 12, 10, 10, 255, 10, 10, 10, 255, 250, 0, 0, 255];
        let (a, b) = merge_colors(&mut o, 5);
        assert_eq!((a, b), (3, 2));
        assert_eq!(&o[4..7], &[10, 10, 10]);
    }
}
