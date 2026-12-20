//! 레이어 합성 (웹 layers2.js · mods.js 를 옮김)
//! 불투명도·섞는 방식, 아래 모양 안에만(clip), 가리개(mask), 묶음(group), 비파괴 모디파이어(색 수정·외곽선).

use crate::color::{hex, lab64, lab_fit64, unhex, Px, CLEAR};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Blend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
    Darken,
    Lighten,
}

impl Blend {
    pub const ALL: [Blend; 7] = [
        Blend::Normal,
        Blend::Multiply,
        Blend::Screen,
        Blend::Overlay,
        Blend::Add,
        Blend::Darken,
        Blend::Lighten,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Blend::Normal => "보통",
            Blend::Multiply => "곱하기(어둡게 겹침)",
            Blend::Screen => "스크린(밝게 겹침)",
            Blend::Overlay => "오버레이(대비)",
            Blend::Add => "더하기(빛)",
            Blend::Darken => "더 어두운 색만",
            Blend::Lighten => "더 밝은 색만",
        }
    }
    pub fn short(self) -> &'static str {
        self.name().split('(').next().unwrap_or("")
    }
    fn apply(self, s: f64, d: f64) -> f64 {
        match self {
            Blend::Multiply => s * d / 255.0,
            Blend::Screen => 255.0 - (255.0 - s) * (255.0 - d) / 255.0,
            Blend::Overlay => {
                if d < 128.0 {
                    2.0 * s * d / 255.0
                } else {
                    255.0 - 2.0 * (255.0 - s) * (255.0 - d) / 255.0
                }
            }
            Blend::Add => (s + d).min(255.0),
            Blend::Darken => s.min(d),
            Blend::Lighten => s.max(d),
            Blend::Normal => s,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModKind {
    Color,
    Outline,
}

/// 비파괴 모디파이어. 색 수정: h(-180~180°) s l c(-100~100) o(0~100) rec(하위에도) / 외곽선: w(1~4) col pos(outer·center·inner) cn(4·8)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Modifier {
    pub t: ModKind,
    pub on: bool,
    pub h: i32,
    pub s: i32,
    pub l: i32,
    pub c: i32,
    pub o: i32,
    pub rec: bool,
    pub w: i32,
    pub col: String,
    pub pos: String,
    pub cn: u8,
}

impl Default for Modifier {
    fn default() -> Self {
        Self::color()
    }
}

impl Modifier {
    pub fn color() -> Self {
        Self {
            t: ModKind::Color,
            on: true,
            h: 0,
            s: 0,
            l: 0,
            c: 0,
            o: 100,
            rec: false,
            w: 1,
            col: "#2a1a12".into(),
            pos: "outer".into(),
            cn: 4,
        }
    }
    pub fn outline(col: Px) -> Self {
        Self {
            t: ModKind::Outline,
            col: hex(col),
            ..Self::color()
        }
    }
    pub fn name(&self) -> &'static str {
        match self.t {
            ModKind::Color => "색 수정",
            ModKind::Outline => "외곽선",
        }
    }
}

pub fn mods_on(m: &[Modifier]) -> bool {
    m.iter().any(|m| m.on)
}

pub fn mod_opacity(m: &[Modifier]) -> f64 {
    m.iter().fold(1.0, |k, m| {
        if m.on && m.t == ModKind::Color {
            k * m.o.clamp(0, 100) as f64 / 100.0
        } else {
            k
        }
    })
}

pub fn has_outline_mod(m: &[Modifier]) -> bool {
    m.iter().any(|m| m.on && m.t == ModKind::Outline)
}

/// 색 하나 바꾸기(OKLCh). 같은 색은 캐시.
struct ColorFn {
    h: f64,
    sk: f64,
    lk: f64,
    ck: f64,
    cache: HashMap<[u8; 3], [u8; 3]>,
}
impl ColorFn {
    fn new(m: &Modifier) -> Self {
        Self {
            h: m.h as f64 * std::f64::consts::PI / 180.0,
            sk: 1.0 + m.s as f64 / 100.0,
            lk: m.l as f64 / 100.0,
            ck: 1.0 + m.c as f64 / 100.0,
            cache: HashMap::new(),
        }
    }
    fn apply(&mut self, c: Px) -> Px {
        let k = [c[0], c[1], c[2]];
        if let Some(v) = self.cache.get(&k) {
            return [v[0], v[1], v[2], c[3]];
        }
        let [l0, a, b] = lab64([c[0] as f64, c[1] as f64, c[2] as f64]);
        let mut cc = a.hypot(b);
        let h = b.atan2(a) + self.h;
        cc *= self.sk.max(0.0);
        let mut l = if self.lk > 0.0 {
            l0 + (1.0 - l0) * self.lk
        } else {
            l0 + l0 * self.lk
        };
        l = (0.5 + (l - 0.5) * self.ck).clamp(0.0, 1.0);
        let v = lab_fit64(l, cc, h);
        let v = [v[0] as u8, v[1] as u8, v[2] as u8];
        self.cache.insert(k, v);
        [v[0], v[1], v[2], c[3]]
    }
}

/// 외곽선 모디파이어: 칠한 칸의 바깥 w칸 / 안쪽 가장자리 w칸 (버퍼 w×h 전체)
fn outline_fn(buf: &mut [Px], w: usize, h: usize, m: &Modifier) {
    let ww = m.w.clamp(1, 4) as usize;
    let col = unhex(&m.col).unwrap_or([0x2a, 0x1a, 0x12, 255]);
    let cc = [col[0], col[1], col[2], 255];
    let d8 = m.cn == 8;
    let in_n = match m.pos.as_str() {
        "inner" => ww,
        "center" => ww >> 1,
        _ => 0,
    };
    let out_n = ww - in_n;
    let a: Vec<u8> = buf.iter().map(|p| (p[3] != 0) as u8).collect();
    let ring = |cur: &[u8], want: u8| {
        let mut e = vec![];
        for y in 0..h as i64 {
            for x in 0..w as i64 {
                let i = y as usize * w + x as usize;
                if cur[i] != want {
                    continue;
                }
                let mut hit = false;
                'o: for dy in -1..=1i64 {
                    for dx in -1..=1i64 {
                        if (dx == 0 && dy == 0) || (!d8 && dx != 0 && dy != 0) {
                            continue;
                        }
                        let (xx, yy) = (x + dx, y + dy);
                        let inb = xx >= 0 && yy >= 0 && xx < w as i64 && yy < h as i64;
                        let v = inb && cur[yy as usize * w + xx as usize] != 0;
                        if if want == 1 { !inb || !v } else { v } {
                            hit = true;
                            break 'o;
                        }
                    }
                }
                if hit {
                    e.push(i);
                }
            }
        }
        e
    };
    if out_n > 0 {
        let mut cur = a.clone();
        for _ in 0..out_n {
            for i in ring(&cur, 0) {
                cur[i] = 1;
                buf[i] = cc;
            }
        }
    }
    if in_n > 0 {
        let mut cur = a.clone();
        for _ in 0..in_n {
            for i in ring(&cur, 1) {
                cur[i] = 0;
                buf[i] = cc;
            }
        }
    }
}

/// 버퍼(w×h)에 모디파이어를 순서대로
pub fn apply_mods(buf: &mut [Px], w: usize, h: usize, mods: &[Modifier]) {
    for m in mods {
        if !m.on {
            continue;
        }
        match m.t {
            ModKind::Color => {
                if m.h == 0 && m.s == 0 && m.l == 0 && m.c == 0 {
                    continue;
                }
                let mut f = ColorFn::new(m);
                for p in buf.iter_mut() {
                    if p[3] != 0 {
                        *p = f.apply(*p);
                    }
                }
            }
            ModKind::Outline => outline_fn(buf, w, h, m),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    #[serde(default)]
    pub mods: Vec<Modifier>,
}

/// 합성에 필요한 레이어 한 장의 모습
pub struct LayerView<'a> {
    pub px: &'a [Px],
    pub visible: bool,
    pub opacity: f64,
    pub blend: Blend,
    pub clip: bool,
    pub mask: Option<&'a [bool]>,
    pub group: Option<u32>,
    pub mods: &'a [Modifier],
    /// 떠 있는 조각(고른 레이어 위에 얹혀 보여요): (w, h, px, x, y)
    pub floating: Option<(usize, usize, &'a [Px], i32, i32)>,
    /// 외곽선 자동 레이어
    pub auto: bool,
}

/// 상자 영역 [x0..=x1, y0..=y1]
#[derive(Clone, Copy)]
pub struct Area {
    pub x0: usize,
    pub y0: usize,
    pub rw: usize,
    pub rh: usize,
    pub w: usize,
    #[allow(dead_code)]
    pub h: usize,
}

impl LayerView<'_> {
    /// 영역 안의 칸 색(가리개 빼고, 떠 있는 조각 포함)
    fn region(&self, a: &Area) -> Vec<Px> {
        let mut out = vec![CLEAR; a.rw * a.rh];
        for y in 0..a.rh {
            let row = (a.y0 + y) * a.w + a.x0;
            out[y * a.rw..(y + 1) * a.rw].copy_from_slice(&self.px[row..row + a.rw]);
            if let Some(m) = self.mask {
                for x in 0..a.rw {
                    if m[row + x] {
                        out[y * a.rw + x] = CLEAR;
                    }
                }
            }
        }
        if let Some((fw, fh, fpx, fx, fy)) = self.floating {
            for yy in 0..fh {
                for xx in 0..fw {
                    let p = fpx[yy * fw + xx];
                    if p[3] == 0 {
                        continue;
                    }
                    let (tx, ty) = (fx + xx as i32, fy + yy as i32);
                    if tx < a.x0 as i32 || ty < a.y0 as i32 || tx >= (a.x0 + a.rw) as i32 || ty >= (a.y0 + a.rh) as i32 {
                        continue;
                    }
                    out[(ty as usize - a.y0) * a.rw + tx as usize - a.x0] = p;
                }
            }
        }
        out
    }
}

fn group_visible(groups: &[Group], g: Option<u32>) -> bool {
    g.is_none_or(|g| groups.iter().find(|x| x.id == g).is_none_or(|x| x.visible))
}

/// 아래 기준 레이어의 '하위에도 적용' 색 수정을 물려받아요(clip으로 이어진 위 레이어).
fn inherited(ls: &[LayerView], k: usize) -> Vec<Modifier> {
    if !ls[k].clip {
        return vec![];
    }
    let mut j = k as i64 - 1;
    while j >= 0 && ls[j as usize].clip && !ls[j as usize].auto {
        j -= 1;
    }
    if j < 0 {
        return vec![];
    }
    ls[j as usize]
        .mods
        .iter()
        .filter(|m| m.on && m.t == ModKind::Color && m.rec)
        .cloned()
        .collect()
}

/// 레이어 하나를 F에 얹고 다음 레이어의 clip 기준을 돌려줘요.
fn comp_layer(
    f: &mut [Px],
    ls: &[LayerView],
    k: usize,
    groups: &[Group],
    clip_a: Option<Vec<bool>>,
    clip_need: bool,
    a: &Area,
) -> Option<Vec<bool>> {
    let l = &ls[k];
    let shown = l.visible && group_visible(groups, l.group);
    let mut d = l.region(a);
    let mut op = l.opacity;
    let mut mods: Vec<Modifier> = l.mods.to_vec();
    mods.extend(inherited(ls, k));
    if mods_on(&mods) {
        apply_mods(&mut d, a.rw, a.rh, &mods);
        op *= mod_opacity(&mods);
    }
    let mut next = if !l.clip && clip_need {
        Some(vec![false; a.rw * a.rh])
    } else {
        None
    };
    for (i, c) in d.iter().enumerate() {
        if c[3] == 0 {
            continue;
        }
        if shown {
            if let Some(n) = &mut next {
                n[i] = true;
            }
        }
        if !shown || op <= 0.0 {
            continue;
        }
        if l.clip {
            if let Some(ca) = &clip_a {
                if !ca[i] {
                    continue;
                }
            }
        }
        let opi = op * c[3] as f64 / 255.0;
        let q = &mut f[i];
        let da = q[3] as f64;
        if da == 0.0 {
            *q = [c[0], c[1], c[2], (c[3] as f64 * op).round() as u8];
            continue;
        }
        for kk in 0..3 {
            let dd = q[kk] as f64;
            q[kk] = (dd + (l.blend.apply(c[kk] as f64, dd) - dd) * opi).round().clamp(0.0, 255.0) as u8;
        }
        q[3] = (da + (255.0 - da) * opi).round().clamp(0.0, 255.0) as u8;
    }
    next.or(clip_a)
}

/// T를 F 위에 '보통'으로 얹기(알파 합성)
fn over_buf(f: &mut [Px], t: &[Px], op: f64) {
    for (q, s) in f.iter_mut().zip(t) {
        let sa = s[3] as f64 / 255.0 * op;
        if sa == 0.0 {
            continue;
        }
        let da = q[3] as f64 / 255.0;
        let oa = sa + da * (1.0 - sa);
        for k in 0..3 {
            q[k] = ((s[k] as f64 * sa + q[k] as f64 * da * (1.0 - sa)) / oa).round() as u8;
        }
        q[3] = (oa * 255.0).round() as u8;
    }
}

/// 합성 전체. 영역 밖 칸이 필요한 모디파이어(외곽선, 묶음 모디파이어)가 있으면 부르는 쪽이 전체 영역을 줘야 해요.
pub fn composite(ls: &[LayerView], groups: &[Group], a: &Area) -> Vec<Px> {
    let mut f = vec![CLEAR; a.rw * a.rh];
    let clip_need = ls.iter().any(|l| l.clip);
    let mut clip_a: Option<Vec<bool>> = if clip_need { Some(vec![false; a.rw * a.rh]) } else { None };
    let mut k = 0;
    while k < ls.len() {
        let l = &ls[k];
        let g = l.group.and_then(|g| groups.iter().find(|x| x.id == g));
        if let Some(g) = g {
            if mods_on(&g.mods) && group_visible(groups, l.group) {
                // 묶음 따로 합성
                let mut t = vec![CLEAR; a.rw * a.rh];
                let mut ca = clip_a.clone();
                let mut j = k;
                while j < ls.len() && ls[j].group == l.group && !ls[j].auto {
                    ca = comp_layer(&mut t, ls, j, groups, ca, clip_need, a);
                    j += 1;
                }
                apply_mods(&mut t, a.rw, a.rh, &g.mods);
                over_buf(&mut f, &t, mod_opacity(&g.mods));
                if clip_need {
                    clip_a = Some(t.iter().map(|p| p[3] != 0).collect());
                }
                k = j;
                continue;
            }
        }
        clip_a = comp_layer(&mut f, ls, k, groups, clip_a, clip_need, a);
        k += 1;
    }
    f
}

/// 영역 밖을 봐야 하는 모디파이어가 있는지
pub fn needs_full(ls: &[LayerView], groups: &[Group]) -> bool {
    ls.iter().any(|l| has_outline_mod(l.mods)) || groups.iter().any(|g| mods_on(&g.mods))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(px: &[Px]) -> LayerView<'_> {
        LayerView {
            px,
            visible: true,
            opacity: 1.0,
            blend: Blend::Normal,
            clip: false,
            mask: None,
            group: None,
            mods: &[],
            floating: None,
            auto: false,
        }
    }
    fn area(w: usize, h: usize) -> Area {
        Area {
            x0: 0,
            y0: 0,
            rw: w,
            rh: h,
            w,
            h,
        }
    }

    #[test]
    fn multiply_and_clip() {
        let a = vec![[200, 200, 200, 255], CLEAR];
        let b = vec![[100, 100, 100, 255], [100, 100, 100, 255]];
        let mut vb = view(&b);
        vb.blend = Blend::Multiply;
        vb.clip = true;
        let out = composite(&[view(&a), vb], &[], &area(2, 1));
        assert_eq!(out[0], [78, 78, 78, 255]);
        assert_eq!(out[1][3], 0, "clip: 아래가 빈 칸이면 안 보여요");
    }

    #[test]
    fn outline_mod() {
        let mut px = vec![CLEAR; 9];
        px[4] = [255, 0, 0, 255];
        let m = vec![Modifier::outline([0, 0, 0, 255])];
        let mut v = view(&px);
        v.mods = &m;
        let out = composite(&[v], &[], &area(3, 3));
        assert_eq!(out.iter().filter(|p| p[3] != 0).count(), 5);
    }

    #[test]
    fn group_hidden() {
        let px = vec![[1, 2, 3, 255]];
        let mut v = view(&px);
        v.group = Some(7);
        let g = Group {
            id: 7,
            name: "묶음".into(),
            visible: false,
            mods: vec![],
        };
        assert_eq!(composite(&[v], &[g], &area(1, 1))[0][3], 0);
    }
}
