//! 골격·애니메이션 계산(웹 rig.js, view.js 골격 선, alayers.js 합성, core.js 동작 표).
//! 그림을 부위(머리·몸·팔·다리·귀)로 자동으로 나누고, 장(frame)마다 부위를 옮기거나 돌리고 표정을 그려 한 장을 만들어요.
//! 웹은 정사각 N×N 이지만 여기서는 가로 w × 세로 h 로 넓혔어요. 배율 s = max(w,h)/32 (반올림, 최소 1).

use crate::color::{unhex, Px, CLEAR};
use crate::convert::luma;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

pub const PARTS: [&str; 8] = ["head", "body", "armL", "armR", "legL", "legR", "earL", "earR"];
pub const ORDER: [&str; 8] = ["legL", "legR", "body", "earL", "earR", "head", "armL", "armR"];
pub const BONE_PARTS: [&str; 8] = ["body", "head", "armL", "armR", "legL", "legR", "earL", "earR"];
pub const OFFKEYS: [&str; 12] = [
    "root", "upper", "arms", "ears", "head", "body", "armL", "armR", "legL", "legR", "earL", "earR",
];
pub const FXID: u8 = PARTS.len() as u8 + 1;
pub const ROT_STEP: f64 = 15.0;
pub const ROT_MAX: f64 = 120.0;

pub fn pname(k: &str) -> &'static str {
    match k {
        "head" => "머리",
        "body" => "몸",
        "armL" => "왼팔",
        "armR" => "오른팔",
        "legL" => "왼다리",
        "legR" => "오른다리",
        "earL" => "왼귀",
        "earR" => "오른귀",
        "root" => "전체 위치",
        "upper" => "상체",
        "arms" => "양팔",
        "ears" => "양귀",
        _ => "?",
    }
}
pub fn pcol(k: &str) -> [u8; 3] {
    match k {
        "head" => [0xff, 0x3d, 0x7f],
        "body" => [0x2f, 0x7b, 0xff],
        "armL" => [0xff, 0xb0, 0x00],
        "armR" => [0xff, 0x6a, 0x00],
        "legL" => [0x16, 0xb7, 0x7a],
        "legR" => [0x7a, 0x4d, 0xff],
        "earL" => [0xe0, 0x40, 0xfb],
        _ => [0x00, 0xb8, 0xd4],
    }
}
pub fn group(k: &str) -> Vec<&'static str> {
    match k {
        "root" => PARTS.to_vec(),
        "upper" => vec!["head", "body", "armL", "armR", "earL", "earR"],
        "arms" => vec!["armL", "armR"],
        "ears" => vec!["earL", "earR"],
        _ => PARTS.iter().copied().filter(|p| *p == k).collect(),
    }
}
fn kids(k: &str) -> Vec<&'static str> {
    if k == "head" {
        vec!["earL", "earR"]
    } else {
        vec![]
    }
}
pub fn parent(p: &str) -> Option<&'static str> {
    match p {
        "head" | "armL" | "armR" => Some("body"),
        "earL" | "earR" => Some("head"),
        _ => None,
    }
}
fn is_upper(p: &str) -> bool {
    matches!(p, "head" | "body" | "armL" | "armR" | "earL" | "earR")
}
pub fn part_id(p: &str) -> u8 {
    PARTS.iter().position(|x| *x == p).map_or(0, |i| i as u8 + 1)
}
/// 고른 칸(selK)에 들어가는 부위 번호들
pub fn sel_ids(k: &str) -> Vec<u8> {
    let mut g = group(k);
    g.extend(kids(k));
    g.iter().map(|p| part_id(p)).collect()
}

/// JS Math.round (반은 올림)
fn jr(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}
fn clampi(v: i32, a: i32, b: i32) -> i32 {
    v.max(a).min(b)
}

// ---------- 저장 형식(웹과 같은 JSON) ----------
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct CellData {
    pub n: usize,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub d: BTreeMap<String, String>,
    /// 벡터 동작 레이어: 칸 대신 선
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<crate::vector::VPath>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Frame {
    pub d: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arms: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ears: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<[f64; 2]>,
    #[serde(rename = "armL", skip_serializing_if = "Option::is_none")]
    pub arm_l: Option<[f64; 2]>,
    #[serde(rename = "armR", skip_serializing_if = "Option::is_none")]
    pub arm_r: Option<[f64; 2]>,
    #[serde(rename = "legL", skip_serializing_if = "Option::is_none")]
    pub leg_l: Option<[f64; 2]>,
    #[serde(rename = "legR", skip_serializing_if = "Option::is_none")]
    pub leg_r: Option<[f64; 2]>,
    #[serde(rename = "earL", skip_serializing_if = "Option::is_none")]
    pub ear_l: Option<[f64; 2]>,
    #[serde(rename = "earR", skip_serializing_if = "Option::is_none")]
    pub ear_r: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rot: Option<BTreeMap<String, f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eyes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blush: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fx: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bcol: Option<String>,
    /// 이 장에서 손본 캐릭터 칸
    #[serde(skip_serializing_if = "Option::is_none")]
    pub px: Option<CellData>,
    /// 이 장의 동작 레이어 칸
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ly: Option<BTreeMap<String, CellData>>,
    /// 벡터 동작 파츠 변형(레이어 id → 값)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vx: Option<BTreeMap<String, crate::vector::VXf>>,
    /// 모르는 값(웹의 벡터 장 정보 등)은 그대로 들고 다녀요
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Frame {
    pub fn off(&self, k: &str) -> Option<[f64; 2]> {
        match k {
            "root" => self.root,
            "upper" => self.upper,
            "arms" => self.arms,
            "ears" => self.ears,
            "head" => self.head,
            "body" => self.body,
            "armL" => self.arm_l,
            "armR" => self.arm_r,
            "legL" => self.leg_l,
            "legR" => self.leg_r,
            "earL" => self.ear_l,
            "earR" => self.ear_r,
            _ => None,
        }
    }
    fn off_mut(&mut self, k: &str) -> Option<&mut Option<[f64; 2]>> {
        Some(match k {
            "root" => &mut self.root,
            "upper" => &mut self.upper,
            "arms" => &mut self.arms,
            "ears" => &mut self.ears,
            "head" => &mut self.head,
            "body" => &mut self.body,
            "armL" => &mut self.arm_l,
            "armR" => &mut self.arm_r,
            "legL" => &mut self.leg_l,
            "legR" => &mut self.leg_r,
            "earL" => &mut self.ear_l,
            "earR" => &mut self.ear_r,
            _ => return None,
        })
    }
    /// 위치 옮김: 0.5칸 단위, ±8칸
    pub fn set_off(&mut self, k: &str, v: [f64; 2]) {
        let v = v.map(|n| ((n * 2.0 + 0.5).floor() / 2.0).clamp(-8.0, 8.0));
        if let Some(slot) = self.off_mut(k) {
            *slot = if v[0] == 0.0 && v[1] == 0.0 { None } else { Some(v) };
        }
    }
    pub fn rot_of(&self, p: &str) -> f64 {
        self.rot.as_ref().and_then(|r| r.get(p)).copied().unwrap_or(0.0)
    }
    /// 돌리기: 15° 단위, ±120°
    pub fn set_rot(&mut self, k: &str, deg: f64) {
        let deg = ((deg / ROT_STEP + 0.5).floor() * ROT_STEP).clamp(-ROT_MAX, ROT_MAX);
        for p in rot_keys(k) {
            let r = self.rot.get_or_insert_with(BTreeMap::new);
            if deg != 0.0 {
                r.insert(p.to_string(), deg);
            } else {
                r.remove(p);
            }
        }
        if self.rot.as_ref().is_some_and(|r| r.is_empty()) {
            self.rot = None;
        }
    }
}

pub fn rot_keys(k: &str) -> Vec<&'static str> {
    let g: Vec<&'static str> = match k {
        "upper" => vec!["body"],
        "root" => vec!["armL", "armR", "legL", "legR", "earL", "earR"],
        _ => group(k),
    };
    g.into_iter().filter(|p| BONE_PARTS.contains(p)).collect()
}

fn def_true() -> bool {
    true
}
fn def_one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ALayer {
    pub id: String,
    pub name: String,
    #[serde(default = "def_true")]
    pub vis: bool,
    #[serde(default = "def_one")]
    pub op: f64,
    /// 모든 장 공통
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sh: bool,
    /// 모디파이어(색 수정·외곽선): 이 레이어 칸에 합성할 때만 걸어요
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<crate::layers::Modifier>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl ALayer {
    pub fn is_vec(&self) -> bool {
        self.extra.get("kind").and_then(|v| v.as_str()) == Some("vector")
    }
    pub fn char() -> Self {
        Self {
            id: "char".into(),
            name: "캐릭터".into(),
            vis: true,
            op: 1.0,
            sh: false,
            mods: vec![],
            extra: Map::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Anim {
    pub id: String,
    pub name: String,
    #[serde(rename = "loop", default)]
    pub looped: bool,
    pub frames: Vec<Frame>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<ALayer>,
    #[serde(rename = "lyD", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ly_d: BTreeMap<String, CellData>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Anim {
    pub fn layers(&self) -> Vec<ALayer> {
        if self.layers.is_empty() {
            vec![ALayer::char()]
        } else {
            self.layers.clone()
        }
    }
    pub fn total_ms(&self) -> u32 {
        self.frames.iter().map(|f| f.d).sum()
    }
}

const DEF_ANIMS: &str = r#"[
 {"id":"idle","name":"대기","loop":true,"frames":[{"d":450},{"d":450,"head":[0,1],"arms":[0,1]},{"d":450},{"d":450,"head":[0,1],"arms":[0,1]},{"d":350,"earR":[0,1]},{"d":130,"eyes":"closed"},{"d":350}]},
 {"id":"walk","name":"걷기","loop":true,"frames":[{"d":170,"legL":[0,-1],"armR":[0,-1]},{"d":170,"upper":[0,1],"earL":[0,1]},{"d":170,"legR":[0,-1],"armL":[0,-1]},{"d":170,"upper":[0,1],"earR":[0,1]}]},
 {"id":"joy","name":"기쁨","loop":false,"frames":[{"d":150,"upper":[0,1],"eyes":"happy"},{"d":110,"root":[0,-2],"arms":[0,-2],"ears":[0,1],"eyes":"happy","mouth":"open"},{"d":170,"root":[0,-4],"arms":[0,-2],"ears":[0,1],"eyes":"happy","mouth":"open"},{"d":110,"root":[0,-2],"arms":[0,-1],"eyes":"happy","fx":"heart"},{"d":150,"upper":[0,1],"eyes":"happy","fx":"heart"},{"d":320,"eyes":"happy"}]},
 {"id":"eat","name":"먹기","loop":false,"frames":[{"d":220,"head":[0,1],"mouth":"open"},{"d":220},{"d":220,"head":[0,1],"mouth":"open"},{"d":220},{"d":420,"eyes":"happy","fx":"note"}]},
 {"id":"sleep","name":"잠","loop":true,"frames":[{"d":650,"upper":[0,1],"ears":[0,1],"eyes":"closed","fx":"z1"},{"d":650,"upper":[0,1],"head":[0,1],"ears":[0,1],"eyes":"closed","fx":"z2"}]}]"#;

pub fn def_anims() -> Vec<Anim> {
    serde_json::from_str(DEF_ANIMS).expect("기본 동작 표")
}

/// 효과 글자(32 기준 칸): (색, 무늬, 머리 오른쪽 위에서 위치, 배율)
pub struct Fx {
    pub c: &'static str,
    pub p: &'static [&'static str],
    pub at: [i32; 2],
    pub k: i32,
}
pub const FX_KEYS: [(&str, &str); 6] = [
    ("z1", "잠 z"),
    ("z2", "잠 Z"),
    ("heart", "하트"),
    ("sweat", "땀"),
    ("note", "음표"),
    ("bang", "느낌표"),
];
pub fn fx(k: &str) -> Option<Fx> {
    Some(match k {
        "z1" => Fx {
            c: "#29331f",
            p: &["XXXX", "..X.", ".X..", "XXXX"],
            at: [1, 1],
            k: 1,
        },
        "z2" => Fx {
            c: "#29331f",
            p: &["XXXX", "..X.", ".X..", "XXXX"],
            at: [3, -2],
            k: 2,
        },
        "heart" => Fx {
            c: "#ff4f7a",
            p: &[".X.X.", "XXXXX", "XXXXX", ".XXX.", "..X.."],
            at: [1, -4],
            k: 1,
        },
        "sweat" => Fx {
            c: "#4aa8ff",
            p: &[".X.", "XXX", "XXX", ".X."],
            at: [0, 2],
            k: 1,
        },
        "note" => Fx {
            c: "#3b2a4a",
            p: &["..XX", "..X.", "..X.", "XXX.", "XX.."],
            at: [2, -4],
            k: 1,
        },
        "bang" => Fx {
            c: "#ff3b30",
            p: &["X", "X", "X", ".", "X"],
            at: [1, -5],
            k: 1,
        },
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RectI {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}

/// 부위 나누기 설정(웹 rigBy[N])
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Rig {
    /// 경계선을 손으로 고쳤는지 / 얼굴을 손으로 고쳤는지
    pub mg: bool,
    pub mf: bool,
    #[serde(rename = "eyeLink")]
    pub eye_link: bool,
    pub neck: i32,
    pub hip: i32,
    #[serde(rename = "armL")]
    pub arm_l: i32,
    #[serde(rename = "armR")]
    pub arm_r: i32,
    pub split: i32,
    #[serde(rename = "armT")]
    pub arm_t: i32,
    #[serde(rename = "armB")]
    pub arm_b: i32,
    pub ear: i32,
    #[serde(rename = "earX")]
    pub ear_x: i32,
    pub eyes: [Option<Pt>; 2],
    #[serde(rename = "eyeR")]
    pub eye_r: [Option<RectI>; 2],
    pub mouth: Option<Pt>,
    #[serde(rename = "mouthR")]
    pub mouth_r: Option<RectI>,
    pub joints: BTreeMap<String, [f64; 2]>,
}

// ---------- 그림 읽기 ----------
#[derive(Clone)]
pub struct Pic<'a> {
    pub w: usize,
    pub h: usize,
    pub px: &'a [Px],
}
impl Pic<'_> {
    fn op(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && self.px[y as usize * self.w + x as usize][3] > 0
    }
    fn c(&self, x: i32, y: i32) -> [f64; 3] {
        let p = self.px[y as usize * self.w + x as usize];
        [p[0] as f64, p[1] as f64, p[2] as f64]
    }
    fn l(&self, x: i32, y: i32) -> f64 {
        luma(self.c(x, y))
    }
    fn px_at(&self, x: i32, y: i32) -> Px {
        self.px[y as usize * self.w + x as usize]
    }
    pub fn sc(&self) -> i32 {
        sc(self.w, self.h)
    }
    fn wi(&self) -> i32 {
        self.w as i32
    }
    fn hi(&self) -> i32 {
        self.h as i32
    }
}
pub fn sc(w: usize, h: usize) -> i32 {
    jr(w.max(h) as f64 / 32.0).max(1)
}

fn segs(p: &Pic, y: i32, x0: i32, x1: i32) -> Vec<[i32; 2]> {
    let mut r = vec![];
    let mut s0 = -1;
    for x in x0..=x1 {
        let o = x < x1 && p.op(x, y);
        if o && s0 < 0 {
            s0 = x;
        } else if !o && s0 >= 0 {
            r.push([s0, x]);
            s0 = -1;
        }
    }
    r
}

/// 경계선 자동 잡기
pub fn auto_guides(p: &Pic, r: &mut Rig) {
    let s = p.sc();
    let (w, h) = (p.wi(), p.hi());
    let (mut top, mut bot, mut l, mut rr) = (-1, -1, w, -1);
    for y in 0..h {
        for x in 0..w {
            if p.op(x, y) {
                if top < 0 {
                    top = y;
                }
                bot = y;
                l = l.min(x);
                rr = rr.max(x);
            }
        }
    }
    if top < 0 {
        r.neck = h >> 1;
        r.hip = (h * 3) >> 2;
        r.arm_l = w >> 2;
        r.arm_r = (w * 3) >> 2;
        r.split = w >> 1;
        r.arm_t = r.neck;
        r.arm_b = h;
        r.ear = 0;
        r.ear_x = w >> 1;
        return;
    }
    let hh = (bot - top + 1) as f64;
    let ext = |y: i32| {
        let g = segs(p, y, 0, w);
        if g.is_empty() {
            0
        } else {
            g[g.len() - 1][1] - g[0][0]
        }
    };
    let mid = top as f64 + hh / 2.0;
    let mut best = top + jr(hh * 0.35);
    let mut bw = i32::MAX;
    for y in top + jr(hh * 0.35)..=top + jr(hh * 0.65) {
        let ww = ext(y);
        if ww < bw || (ww == bw && (y as f64 - mid).abs() < (best as f64 - mid).abs()) {
            bw = ww;
            best = y;
        }
    }
    let mut hm = 0;
    for y in top..best {
        hm = hm.max(ext(y));
    }
    let neck = if (bw as f64) < hm as f64 * 0.85 { best } else { top + jr(hh * 0.5) };
    let yb = neck + jr((bot - neck) as f64 * 0.7).max(1);
    let (mut ls, mut rs) = (vec![], vec![]);
    let mut stub = false;
    for y in neck..=yb {
        let g = segs(p, y, 0, w);
        if g.len() >= 3 {
            ls.push(g[1][0]);
            rs.push(g[g.len() - 1][0]);
        }
    }
    let med = |a: &[i32]| {
        let mut v = a.to_vec();
        v.sort();
        v[v.len() >> 1]
    };
    let (mut arm_l, mut arm_r);
    if ls.len() as i32 >= 2 * s {
        arm_l = med(&ls);
        arm_r = med(&rs);
    } else {
        let (mut a, mut b) = (w, -1);
        for y in neck.max(bot - jr(hh * 0.12).max(1))..=bot {
            for x in 0..w {
                if p.op(x, y) {
                    a = a.min(x);
                    b = b.max(x);
                }
            }
        }
        arm_l = a;
        arm_r = b + 1;
        let mut out = 0;
        for y in neck..=bot {
            for x in 0..w {
                if p.op(x, y) && (x < arm_l || x >= arm_r) {
                    out += 1;
                }
            }
        }
        if out < 4 * s * s {
            arm_l = l;
            arm_r = rr + 1;
        } else {
            stub = true;
        }
    }
    let mut split = jr((arm_l + arm_r) as f64 / 2.0);
    let mut hip = top + jr(hh * 0.8);
    let mut y = bot;
    while y >= bot - jr(hh * 0.2) {
        let g = segs(p, y, arm_l, arm_r);
        if g.len() >= 2 {
            split = jr((g[0][1] + g[1][0]) as f64 / 2.0);
            let mut t = y;
            while t - 1 > neck && segs(p, t - 1, arm_l, arm_r).len() >= 2 {
                t -= 1;
            }
            hip = t;
            break;
        }
        y -= 1;
    }
    hip = clampi(hip, neck + s, (neck + s).max(bot + 1 - 2 * s));
    let (mut arm_t, mut arm_b) = (neck, h);
    if stub {
        if let Some((a, b, c, d)) = stub_arms(p, neck, bot, arm_l, arm_r, split) {
            arm_t = a;
            arm_b = b;
            arm_l = c;
            arm_r = d;
        }
    }
    r.neck = neck;
    r.hip = hip;
    r.arm_l = arm_l;
    r.arm_r = arm_r;
    r.split = clampi(split, arm_l, arm_r);
    r.arm_t = arm_t;
    r.arm_b = arm_b;
    let (ear, ear_x) = auto_ears(p, top, neck);
    r.ear = ear;
    r.ear_x = ear_x;
}

/// 몸에 붙은 짧은 팔: (armT, armB, armL, armR)
fn stub_arms(p: &Pic, neck: i32, bot: i32, arm_l: i32, arm_r: i32, mid: i32) -> Option<(i32, i32, i32, i32)> {
    let s = p.sc();
    let w = p.wi();
    let (mut yt, mut yb) = (p.hi(), -1);
    for y in neck..=bot {
        for x in 0..w {
            if p.op(x, y) && (x < arm_l || x >= arm_r) {
                yt = yt.min(y);
                yb = yb.max(y);
            }
        }
    }
    if yb < 0 {
        return None;
    }
    let arm_t = neck.max(yt - 1);
    let arm_b = (bot + 1).min(yb + 2);
    let thr = dark_thr(p, neck);
    let edge_c = |x: i32, y: i32| {
        [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            .iter()
            .any(|(xx, yy)| !p.op(*xx, *yy))
    };
    let inner = |x: i32, y: i32| p.op(x, y) && !edge_c(x, y) && p.l(x, y) < thr;
    let lim = (2 * s).max(jr((arm_r - arm_l) as f64 * 0.3));
    let (mut l, mut r, mut pl, mut pr) = (-1, w + 1, 0, 0);
    for y in arm_t..arm_b {
        let (mut a, mut b) = (w, -1);
        for x in 0..w {
            if p.op(x, y) {
                a = a.min(x);
                b = b.max(x);
            }
        }
        if b < 0 {
            continue;
        }
        pl = pl.max(arm_l - a);
        pr = pr.max(b + 1 - arm_r);
        for x in arm_l..mid.min(arm_l + lim) {
            if inner(x, y) {
                l = l.max(x + 1);
            }
        }
        let mut x = arm_r - 1;
        while x >= mid.max(arm_r - lim) {
            if inner(x, y) {
                r = r.min(x);
            }
            x -= 1;
        }
    }
    Some((
        arm_t,
        arm_b,
        if l >= 0 { l } else { mid.min(arm_l + (2 * s).max(pl)) },
        if r <= w { r } else { mid.max(arm_r - (2 * s).max(pr)) },
    ))
}

fn auto_ears(p: &Pic, top: i32, neck: i32) -> (i32, i32) {
    let s = p.sc();
    let (mut y, mut gx, mut n) = (top, 0.0, 0);
    while y < neck {
        let g = segs(p, y, 0, p.wi());
        if g.len() < 2 {
            break;
        }
        gx += (g[0][1] + g[g.len() - 1][0]) as f64 / 2.0;
        n += 1;
        y += 1;
    }
    if n >= 2 * s && y < neck {
        (y, jr(gx / n as f64))
    } else {
        (0, p.wi() >> 1)
    }
}

fn dark_thr(p: &Pic, neck: i32) -> f64 {
    let mut a = vec![];
    for y in 0..neck.min(p.hi()) {
        for x in 0..p.wi() {
            if p.op(x, y) {
                a.push(p.l(x, y));
            }
        }
    }
    if a.is_empty() {
        return 60.0;
    }
    a.sort_by(|x, y| x.partial_cmp(y).unwrap());
    (a[a.len() >> 1] * 0.55).min(120.0)
}

struct Blob {
    n: usize,
    cx: f64,
    cy: f64,
    y1: i32,
    cells: Vec<(i32, i32)>,
}

/// 눈·입 자동 찾기
pub fn auto_face(p: &Pic, r: &mut Rig) {
    let s = p.sc();
    let (w, h) = (p.wi(), p.hi());
    let thr = dark_thr(p, r.neck);
    let dark = |x: i32, y: i32| p.op(x, y) && p.l(x, y) < thr;
    let mut seen = vec![false; (w * h) as usize];
    let mut comps: Vec<Blob> = vec![];
    for y in 0..r.neck.min(h) {
        for x in 0..w {
            if seen[(y * w + x) as usize] || !dark(x, y) {
                continue;
            }
            let mut st = vec![(x, y)];
            let mut cells = vec![];
            seen[(y * w + x) as usize] = true;
            let mut edge = false;
            while let Some(c) = st.pop() {
                cells.push(c);
                for (xx, yy) in [(c.0 - 1, c.1), (c.0 + 1, c.1), (c.0, c.1 - 1), (c.0, c.1 + 1)] {
                    if !p.op(xx, yy) {
                        edge = true;
                        continue;
                    }
                    if yy >= r.neck {
                        continue;
                    }
                    let j = (yy * w + xx) as usize;
                    if !seen[j] && dark(xx, yy) {
                        seen[j] = true;
                        st.push((xx, yy));
                    }
                }
            }
            if edge || cells.len() as i32 > 14 * s * s {
                continue;
            }
            let (mut cx, mut cy, mut y1) = (0.0, 0.0, 0);
            for c in &cells {
                cx += c.0 as f64;
                cy += c.1 as f64;
                y1 = y1.max(c.1);
            }
            cx /= cells.len() as f64;
            cy /= cells.len() as f64;
            comps.push(Blob {
                n: cells.len(),
                cx,
                cy,
                y1,
                cells,
            });
        }
    }
    let seed = |c: &Blob| {
        let mut b = c.cells[0];
        let mut bd = 1e9;
        for q in &c.cells {
            let d = (q.0 as f64 - c.cx).powi(2) + (q.1 as f64 - c.cy).powi(2);
            if d < bd {
                bd = d;
                b = *q;
            }
        }
        Pt { x: b.0, y: b.1 }
    };
    let sf = s as f64;
    let mut best: Option<(usize, usize)> = None;
    let mut bs = -1e9;
    for i in 0..comps.len() {
        for j in i + 1..comps.len() {
            let (a, b) = (&comps[i], &comps[j]);
            if (a.cy - b.cy).abs() > 2.0 * sf || (a.cx - b.cx).abs() < 3.0 * sf {
                continue;
            }
            let v = a.n as f64 + b.n as f64 - (a.n as f64 - b.n as f64).abs() * 0.5 - (a.cy - b.cy).abs();
            if v > bs {
                bs = v;
                best = Some(if a.cx < b.cx { (i, j) } else { (j, i) });
            }
        }
    }
    let Some((il, ir)) = best else {
        r.eyes = [None, None];
        r.mouth = None;
        r.eye_r = [None, None];
        r.mouth_r = None;
        return;
    };
    let (el, er) = (&comps[il], &comps[ir]);
    let eb = el.y1.max(er.y1);
    let mut mouth = None;
    let mut mc = None;
    let mut md = 1e9;
    for (k, c) in comps.iter().enumerate() {
        if k == il || k == ir || c.cy <= eb as f64 || c.cx < el.cx - sf || c.cx > er.cx + sf {
            continue;
        }
        let d = (c.cx - (el.cx + er.cx) / 2.0).powi(2) + (c.cy - eb as f64).powi(2);
        if d < md {
            md = d;
            mouth = Some(seed(c));
            mc = Some(k);
        }
    }
    if mouth.is_none() {
        let mx = jr((el.cx + er.cx) / 2.0);
        let my = eb + 2 * s;
        if my < r.neck && p.op(mx, my) {
            mouth = Some(Pt { x: mx, y: my });
        }
    }
    let eyes = [seed(el), seed(er)];
    let mut eye_r = [Some(eye_rect_at(p, eyes[0], thr)), Some(eye_rect_at(p, eyes[1], thr))];
    if r.eye_link {
        link_eyes(&mut eye_r, s, w, h);
    }
    r.eyes = [Some(eyes[0]), Some(eyes[1])];
    r.mouth = mouth;
    r.eye_r = eye_r;
    r.mouth_r = mouth.map(|m| mouth_rect_for(m, mc.map(|k| &comps[k].cells[..]), s, w, h));
}

fn eye_box(p: &Pic, e: Pt, thr: f64) -> [i32; 4] {
    let r4 = 4 * p.sc();
    let mut b = [e.x, e.y, e.x, e.y];
    let dark = |x: i32, y: i32| p.op(x, y) && p.l(x, y) < thr;
    if !dark(e.x, e.y) {
        return b;
    }
    let w = p.wi();
    let mut seen = std::collections::HashSet::new();
    seen.insert(e.y * w + e.x);
    let mut st = vec![(e.x, e.y)];
    while let Some((x, y)) = st.pop() {
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        for (xx, yy) in [
            (x - 1, y),
            (x + 1, y),
            (x, y - 1),
            (x, y + 1),
            (x - 1, y - 1),
            (x + 1, y - 1),
            (x - 1, y + 1),
            (x + 1, y + 1),
        ] {
            let j = yy * w + xx;
            if (xx - e.x).abs() > r4 || (yy - e.y).abs() > r4 || seen.contains(&j) || !dark(xx, yy) {
                continue;
            }
            seen.insert(j);
            st.push((xx, yy));
        }
    }
    b
}

fn eye_rect_at(p: &Pic, e: Pt, thr: f64) -> RectI {
    let mut b = eye_box(p, e, thr);
    let s = p.sc();
    let skin = skin_around(p, b, thr);
    let hi = (luma([skin[0] as f64, skin[1] as f64, skin[2] as f64]) + 18.0).max(200.0);
    for _ in 0..2 {
        let [x0, y0, x1, y1] = b;
        let mut g = false;
        for y in y0 - 1..=y1 + 1 {
            for x in x0 - 1..=x1 + 1 {
                if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                    continue;
                }
                if !p.op(x, y) {
                    continue;
                }
                let l = p.l(x, y);
                if l < hi && l >= thr {
                    continue;
                }
                if (x < x0 || x > x1) && x1 - x0 + 1 >= 6 * s {
                    continue;
                }
                if (y < y0 || y > y1) && y1 - y0 + 1 >= 6 * s {
                    continue;
                }
                b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
                g = true;
            }
        }
        if !g {
            break;
        }
    }
    RectI {
        x0: b[0],
        y0: b[1],
        w: b[2] - b[0] + 1,
        h: b[3] - b[1] + 1,
    }
}

fn mouth_rect_for(m: Pt, cells: Option<&[(i32, i32)]>, s: i32, w: i32, h: i32) -> RectI {
    let mut rc = if let Some(c) = cells {
        let (mut a, mut b) = (i32::MAX, -1);
        for q in c {
            a = a.min(q.0);
            b = b.max(q.0);
        }
        let ww = clampi(b - a + 1, 2 * s, 6 * s);
        RectI {
            x0: jr((a + b + 1) as f64 / 2.0 - ww as f64 / 2.0),
            y0: m.y - (s >> 1),
            w: ww,
            h: 2 * s,
        }
    } else {
        RectI {
            x0: m.x - s,
            y0: m.y - (s >> 1),
            w: 2 * s,
            h: 2 * s,
        }
    };
    clamp_rect(&mut rc, w, h);
    rc
}

pub fn clamp_rect(rc: &mut RectI, w: i32, h: i32) {
    rc.x0 = clampi(rc.x0, 0, w - rc.w);
    rc.y0 = clampi(rc.y0, 0, h - rc.h);
}

pub fn grow_rect(rc: &mut RectI, dw: i32, dh: i32, s: i32, w: i32, h: i32) {
    let mx = 9 * s;
    if dw > 0 && rc.w < mx {
        if rc.w % 2 != 0 {
            rc.x0 -= 1;
        }
        rc.w += 1;
    }
    if dw < 0 && rc.w > 1 {
        if rc.w % 2 == 0 {
            rc.x0 += 1;
        }
        rc.w -= 1;
    }
    if dh > 0 && rc.h < mx {
        if rc.h % 2 != 0 {
            rc.y0 -= 1;
        }
        rc.h += 1;
    }
    if dh < 0 && rc.h > 1 {
        if rc.h % 2 == 0 {
            rc.y0 += 1;
        }
        rc.h -= 1;
    }
    clamp_rect(rc, w, h);
}

fn link_eyes(rs: &mut [Option<RectI>; 2], s: i32, w: i32, h: i32) {
    let (Some(a), Some(b)) = (rs[0], rs[1]) else { return };
    let mw = a.w.max(b.w);
    for rc in rs.iter_mut().flatten() {
        for _ in 0..20 {
            if rc.w >= mw {
                break;
            }
            grow_rect(rc, 1, 0, s, w, h);
        }
    }
    let (a, b) = (rs[0].unwrap(), rs[1].unwrap());
    if (a.y0 - b.y0).abs() <= s {
        let y0 = a.y0.min(b.y0);
        let y1 = (a.y0 + a.h).max(b.y0 + b.h);
        for rc in rs.iter_mut().flatten() {
            rc.y0 = y0;
            rc.h = (y1 - y0).min(9 * s);
            clamp_rect(rc, w, h);
        }
    } else {
        let mh = a.h.max(b.h);
        for rc in rs.iter_mut().flatten() {
            for _ in 0..20 {
                if rc.h >= mh {
                    break;
                }
                grow_rect(rc, 0, 1, s, w, h);
            }
        }
    }
}

fn skin_around(p: &Pic, b: [i32; 4], thr: f64) -> Px {
    let mut order: Vec<Px> = vec![];
    let mut cnt: HashMap<Px, usize> = HashMap::new();
    for y in b[1] - 1..=b[3] + 1 {
        for x in b[0] - 1..=b[2] + 1 {
            if x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3] {
                continue;
            }
            if !p.op(x, y) || p.l(x, y) < thr {
                continue;
            }
            let mut c = p.px_at(x, y);
            c[3] = 255;
            *cnt.entry(c).or_insert_with(|| {
                order.push(c);
                0
            }) += 1;
        }
    }
    let mut best = None;
    let mut bn = 0;
    for c in order {
        if cnt[&c] > bn {
            bn = cnt[&c];
            best = Some(c);
        }
    }
    best.unwrap_or([255, 214, 180, 255])
}

/// 눈·입 상자는 머리 줄(목 위) 안에만
pub fn fit_head(r: &mut Rig) {
    let neck = r.neck;
    for rc in r.eye_r.iter_mut().flatten().chain(r.mouth_r.iter_mut()) {
        rc.h = rc.h.min(neck.max(1));
        if rc.y0 + rc.h > neck {
            rc.y0 = (neck - rc.h).max(0);
        }
    }
    if let Some(m) = r.mouth_r {
        r.mouth = Some(Pt {
            x: m.x0 + ((m.w - 1) >> 1),
            y: m.y0 + ((m.h - 1) >> 1),
        });
    }
}

/// 경계선 하나 옮기기(웹 setGuide). 손으로 고친 것으로 표시해요.
pub fn set_guide(r: &mut Rig, k: &str, v: i32, w: i32, h: i32) {
    match k {
        "neck" => r.neck = clampi(v, 1, r.hip - 1),
        "hip" => r.hip = clampi(v, r.neck + 1, h - 1),
        "armL" => r.arm_l = clampi(v, 0, r.arm_r - 1),
        "armR" => r.arm_r = clampi(v, r.arm_l + 1, w),
        "armT" => r.arm_t = clampi(v, r.neck, r.arm_b - 1),
        "armB" => r.arm_b = clampi(v, r.neck.max(r.arm_t) + 1, h),
        "ear" => r.ear = clampi(v, 0, r.neck - 1),
        "earX" => r.ear_x = clampi(v, 1, w - 1),
        _ => r.split = clampi(v, r.arm_l, r.arm_r),
    }
    r.split = clampi(r.split, r.arm_l, r.arm_r);
    r.mg = true;
}

/// 고른 칸(rsel)을 화살표로 고치기(웹 adjustSel)
pub fn adjust_sel(r: &mut Rig, rsel: &str, dx: i32, dy: i32, w: i32, h: i32) {
    if rsel == "eye0" || rsel == "eye1" || rsel == "mouth" {
        let rc = if rsel == "mouth" {
            r.mouth_r.as_mut()
        } else {
            r.eye_r[if rsel == "eye0" { 0 } else { 1 }].as_mut()
        };
        if let Some(rc) = rc {
            rc.x0 += dx;
            rc.y0 += dy;
            clamp_rect(rc, w, h);
            r.mf = true;
        }
        return;
    }
    let (at, ab) = arm_rows(r);
    let g = |r: &mut Rig, k: &str, v: i32| set_guide(r, k, v, w, h);
    match rsel {
        "head" => {
            if dy != 0 {
                g(r, "neck", r.neck + dy)
            }
        }
        "body" => {
            if dy > 0 {
                g(r, "hip", r.hip + dy);
                g(r, "neck", r.neck + dy);
            } else if dy < 0 {
                g(r, "neck", r.neck + dy);
                g(r, "hip", r.hip + dy);
            }
        }
        "armL" | "armR" => {
            if dx != 0 {
                let v = if rsel == "armL" { r.arm_l } else { r.arm_r };
                g(r, rsel, v + dx);
            }
            if dy != 0 {
                r.arm_t = at;
                r.arm_b = ab;
                if dy > 0 {
                    if ab < h {
                        g(r, "armB", ab + dy);
                    }
                    g(r, "armT", at + dy);
                } else {
                    g(r, "armT", at + dy);
                    if ab < h {
                        g(r, "armB", ab + dy);
                    }
                }
            }
        }
        "legL" | "legR" => {
            if dy != 0 {
                g(r, "hip", r.hip + dy);
            }
            if dx != 0 {
                g(r, "split", r.split + dx);
            }
        }
        "earL" | "earR" => {
            if dy != 0 {
                g(r, "ear", r.ear + dy);
            }
            if dx != 0 {
                g(r, "earX", r.ear_x + dx);
            }
        }
        _ => {}
    }
}

pub fn arm_rows(r: &Rig) -> (i32, i32) {
    (r.neck.max(r.arm_t), r.arm_b)
}

/// 칸마다 부위 번호(1~8, PARTS 순서)
pub fn part_map(r: &Rig, w: usize, h: usize) -> Vec<u8> {
    let (at, ab) = arm_rows(r);
    let ey = r.ear.min(r.neck);
    let ex = r.ear_x;
    let mut pm = vec![0u8; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let side = x < r.arm_l || x >= r.arm_r;
            let p = if y < r.neck {
                if y < ey {
                    if x < ex {
                        "earL"
                    } else {
                        "earR"
                    }
                } else {
                    "head"
                }
            } else if side && y >= at && y < ab {
                if x < r.arm_l {
                    "armL"
                } else {
                    "armR"
                }
            } else if y < r.hip {
                "body"
            } else if x < r.split {
                "legL"
            } else {
                "legR"
            };
            pm[y as usize * w + x as usize] = part_id(p);
        }
    }
    pm
}

fn under_arms(p: &Pic, r: &Rig, pm: &[u8], dk: Px, thr: f64) -> Vec<(usize, Px)> {
    let mut out = vec![];
    let (at, ab) = arm_rows(r);
    let (w, h) = (p.wi(), p.hi());
    let bi = part_id("body");
    for (k, dir) in [("armL", 1), ("armR", -1)] {
        let ai = part_id(k);
        let edge = |y: i32| -> Option<i32> {
            if y < r.neck || y >= h {
                return None;
            }
            if dir > 0 {
                (0..w).find(|x| p.op(*x, y))
            } else {
                (0..w).rev().find(|x| p.op(*x, y))
            }
        };
        let (e0, e1) = (edge(at - 1), edge(ab));
        if e0.is_none() && e1.is_none() {
            continue;
        }
        for y in at..ab {
            let t = if ab - at > 1 { (y - at) as f64 / (ab - 1 - at) as f64 } else { 0.0 };
            let e = match (e0, e1) {
                (None, Some(b)) => b,
                (Some(a), None) => a,
                (Some(a), Some(b)) => jr(a as f64 + (b - a) as f64 * t),
                _ => unreachable!(),
            };
            let mut fill = None;
            let mut x = if dir > 0 { r.arm_l } else { r.arm_r - 1 };
            while x >= 0 && x < w {
                if p.op(x, y) && pm[(y * w + x) as usize] == bi && p.l(x, y) >= thr {
                    let mut c = p.px_at(x, y);
                    c[3] = 255;
                    fill = Some(c);
                    break;
                }
                x += dir;
            }
            let Some(fill) = fill else { continue };
            for x in 0..w {
                let i = (y * w + x) as usize;
                if pm[i] != ai || !p.op(x, y) {
                    continue;
                }
                let d = (x - e) * dir;
                if d < 0 {
                    continue;
                }
                out.push((i, if d == 0 { dk } else { fill }));
            }
        }
    }
    out
}

fn darkest(p: &Pic) -> Px {
    let mut b = None;
    let mut bl = 1e9;
    for q in p.px {
        if q[3] == 0 {
            continue;
        }
        let l = luma([q[0] as f64, q[1] as f64, q[2] as f64]);
        if l < bl {
            bl = l;
            b = Some([q[0], q[1], q[2], 255]);
        }
    }
    b.unwrap_or([0, 0, 0, 255])
}

/// 골격 준비 결과(웹 R)
pub struct Prep {
    pub w: usize,
    pub h: usize,
    pub src: Vec<Px>,
    pub pm: Vec<u8>,
    pub dk: Px,
    pub eyes: [Option<[i32; 4]>; 2],
    fills: [Vec<(Px, Px)>; 2],
    pub hx1: i32,
    pub hy0: i32,
    pub fy: i32,
    pub fx0: i32,
    pub fx1: i32,
    pub cnt: [usize; 8],
    mskin: Option<Px>,
    pub under: Vec<(usize, Px)>,
    pub rig: Rig,
    /// 동작 파츠 벡터 레이어(장마다 다시 찍어요)
    pub vl: Vec<VaLayer>,
}

/// 동작 파츠 벡터 레이어(그림 레이어에서 가져온 것)
#[derive(Clone)]
pub struct VaLayer {
    pub v: crate::vector::VecData,
    pub mods: Vec<crate::layers::Modifier>,
}

/// 경계선·얼굴이 비었으면 자동으로 채우고 준비해요(웹 ensureRig + prep)
pub fn ensure_rig(px: &[Px], w: usize, h: usize, rig: Option<Rig>) -> Prep {
    let p = Pic { w, h, px };
    let mut r = rig.unwrap_or(Rig {
        eye_link: true,
        ..Default::default()
    });
    if !r.mg {
        auto_guides(&p, &mut r);
    }
    if !r.mf {
        auto_face(&p, &mut r);
    }
    prep(&p, r)
}

pub fn prep(p: &Pic, r: Rig) -> Prep {
    let (w, h) = (p.wi(), p.hi());
    let pm = part_map(&r, p.w, p.h);
    let thr = dark_thr(p, r.neck);
    let dk = darkest(p);
    let eyes = r.eye_r.map(|rc| rc.map(|rc| [rc.x0, rc.y0, rc.x0 + rc.w - 1, rc.y0 + rc.h - 1]));
    let skins = eyes.map(|b| b.map(|b| skin_around(p, b, thr)));
    let fills: [Vec<(Px, Px)>; 2] = [0, 1].map(|k| {
        let (Some(b), Some(sk)) = (eyes[k], skins[k]) else { return vec![] };
        let sl = luma([sk[0] as f64, sk[1] as f64, sk[2] as f64]);
        let ok = |x: i32, y: i32| -> Option<Px> {
            if !p.op(x, y) {
                return None;
            }
            let l = p.l(x, y);
            (l >= thr && (l - sl).abs() <= 40.0).then(|| {
                let mut c = p.px_at(x, y);
                c[3] = 255;
                c
            })
        };
        (b[0]..=b[2])
            .map(|x| {
                let u = ok(x, b[1] - 1);
                let d = ok(x, b[3] + 1);
                (u.or(d).unwrap_or(sk), d.or(u).unwrap_or(sk))
            })
            .collect()
    });
    let (mut hx1, mut hy0, mut fy, mut fx0, mut fx1) = (-1, h, -1, w, -1);
    let mut cnt = [0usize; 8];
    let hd = [part_id("head"), part_id("earL"), part_id("earR")];
    for y in 0..h {
        for x in 0..w {
            if !p.op(x, y) {
                continue;
            }
            let pi = pm[(y * w + x) as usize];
            cnt[pi as usize - 1] += 1;
            if hd.contains(&pi) {
                hx1 = hx1.max(x);
                hy0 = hy0.min(y);
            }
            fy = y;
        }
    }
    if fy >= 0 {
        for x in 0..w {
            if p.op(x, fy) {
                fx0 = fx0.min(x);
                fx1 = fx1.max(x);
            }
        }
    }
    let mskin = r.mouth_r.map(|m| skin_around(p, [m.x0, m.y0, m.x0 + m.w - 1, m.y0 + m.h - 1], thr));
    let under = under_arms(p, &r, &pm, dk, thr);
    Prep {
        w: p.w,
        h: p.h,
        src: p.px.to_vec(),
        pm,
        dk,
        eyes,
        fills,
        hx1,
        hy0,
        fy,
        fx0,
        fx1,
        cnt,
        mskin,
        under,
        rig: r,
        vl: vec![],
    }
}

/// 골격 선: 부위마다 관절(j)과 끝(e)
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub j: [f64; 2],
    pub e: [f64; 2],
    pub moved: bool,
}
pub fn bone_defs(r: &Prep) -> HashMap<&'static str, Bone> {
    let mut out = HashMap::new();
    let (w, h) = (r.w, r.h);
    for part in BONE_PARTS {
        let pi = part_id(part);
        let (mut x0, mut y0, mut x1, mut y1) = (w as i32, h as i32, -1, -1);
        for i in 0..w * h {
            if r.pm[i] != pi || r.src[i][3] == 0 {
                continue;
            }
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        if x1 < 0 {
            continue;
        }
        let cx = (x0 + x1 + 1) as f64 / 2.0;
        let (x0f, y0f, y1f) = (x0 as f64, y0 as f64, y1 as f64);
        let _ = x0f;
        let mut b = if part.starts_with('a') || part.starts_with('l') {
            Bone {
                j: [cx, y0f],
                e: [cx, y1f + 1.0],
                moved: false,
            }
        } else if part == "body" {
            Bone {
                j: [cx, y1f + 1.0],
                e: [cx, y1f + 1.0 - (y1f + 1.0 - y0f) * 0.7],
                moved: false,
            }
        } else {
            Bone {
                j: [cx, y1f + 1.0],
                e: [cx, y0f],
                moved: false,
            }
        };
        if let Some(jo) = r.rig.joints.get(part) {
            b.j = *jo;
            b.moved = true;
        }
        out.insert(part, b);
    }
    out
}

/// 부위 원래 좌표 pt 를 자기 회전 → 부모 회전 순서로 돌린 자리
pub fn chain_pt(fr: &Frame, defs: &HashMap<&'static str, Bone>, part: &str, pt: [f64; 2]) -> [f64; 2] {
    let (mut x, mut y) = (pt[0], pt[1]);
    let mut p = Some(part);
    while let Some(q) = p {
        let dg = fr.rot_of(q);
        if let (true, Some(d)) = (dg != 0.0, defs.get(q)) {
            let a = dg.to_radians();
            let (c, n) = (a.cos(), a.sin());
            let (dx, dy) = (x - d.j[0], y - d.j[1]);
            x = d.j[0] + dx * c - dy * n;
            y = d.j[1] + dx * n + dy * c;
        }
        p = parent(q);
    }
    [x, y]
}

/// 부위 위치 옮김(칸)
pub fn off(fr: &Frame, part: &str, s: i32) -> [i32; 2] {
    let (mut dx, mut dy) = (0.0, 0.0);
    let mut add = |v: Option<[f64; 2]>| {
        if let Some(v) = v {
            dx += v[0];
            dy += v[1];
        }
    };
    if is_upper(part) {
        add(fr.upper);
    }
    if part == "armL" || part == "armR" {
        add(fr.arms);
    }
    if part == "earL" || part == "earR" {
        add(fr.head);
        add(fr.ears);
    }
    add(fr.off(part));
    [jr(dx * s as f64), jr(dy * s as f64)]
}

/// 장 그림(여백 없이 w×h): (픽셀, 부위 번호)
pub fn build_frame(r: &Prep, a: &Anim, fr: &Frame) -> (Vec<Px>, Vec<u8>) {
    let (out, ids) = build_char(r, fr);
    al_compose(a, fr, out, ids, r.w, r.h)
}

/// 캐릭터 레이어만(동작 레이어 합성 전): 애니메이션 그리기가 읽고 쓰는 그림
pub fn build_char(r: &Prep, fr: &Frame) -> (Vec<Px>, Vec<u8>) {
    let (w, h) = (r.w, r.h);
    let (wi, hi) = (w as i32, h as i32);
    let s = sc(w, h);
    let fin = Pic { w, h, px: &r.src };
    let mut src = r.src.clone();
    let col = |o: &Option<String>, d: Px| o.as_deref().and_then(unhex).unwrap_or(d);
    let dk = col(&fr.fcol, r.dk);
    let mdk = col(&fr.mcol, r.dk);
    let idk = col(&fr.icol, [232, 101, 126, 255]);
    let bl = col(&fr.bcol, [255, 138, 160, 255]);
    let put = |src: &mut Vec<Px>, x: i32, y: i32, c: Px| {
        if x < 0 || y < 0 || x >= wi || y >= hi {
            return;
        }
        src[(y * wi + x) as usize] = [c[0], c[1], c[2], 255];
    };
    if let Some(ev) = fr.eyes.as_deref() {
        for k in 0..2 {
            let Some(b) = r.eyes[k] else { continue };
            if ev == "wink" && k == 0 {
                continue;
            }
            let fl = &r.fills[k];
            let w = b[2] - b[0] + 1;
            let hh = b[3] - b[1] + 1;
            let yb = b[1] + (hh - 1).min((hh as f64 * 0.6).floor() as i32);
            let cw = (w - 1) as f64 / 2.0;
            let inner = |i: i32| {
                if w > 1 {
                    if k == 0 {
                        i as f64 / (w - 1) as f64
                    } else {
                        (w - 1 - i) as f64 / (w - 1) as f64
                    }
                } else {
                    0.0
                }
            };
            if ev == "angry" {
                for i in 0..w {
                    let yy = b[1] - s - jr((1.0 - inner(i)) * s as f64);
                    for t in 0..s {
                        put(&mut src, b[0] + i, yy + t, dk);
                    }
                }
                continue;
            }
            for y in b[1]..=b[3] {
                for x in b[0]..=b[2] {
                    if fin.op(x, y) {
                        let f = fl[(x - b[0]) as usize];
                        put(&mut src, x, y, if y < yb { f.0 } else { f.1 });
                    }
                }
            }
            for i in 0..w {
                let lift = if ev == "happy" && cw > 0.0 {
                    jr((1.0 - (i as f64 - cw).abs() / cw) * s as f64)
                } else if ev == "sad" {
                    jr(inner(i) * s as f64)
                } else {
                    0
                };
                for t in 0..s {
                    put(&mut src, b[0] + i, yb - lift + t, dk);
                }
            }
        }
    }
    if fr.blush == Some(true) {
        for k in 0..2 {
            let Some(b) = r.eyes[k] else { continue };
            let x0 = if k == 0 { b[0] - s } else { b[2] + 1 - s };
            let y0 = b[3] + 1 + s;
            for y in y0..y0 + s {
                for x in x0..x0 + 2 * s {
                    if fin.op(x, y) {
                        put(&mut src, x, y, bl);
                    }
                }
            }
        }
    }
    let mr = r.rig.mouth_r;
    match (fr.mouth.as_deref(), mr) {
        (Some(m @ ("smile" | "frown")), Some(mr)) => {
            let sk = r.mskin.unwrap_or(r.dk);
            let skl = luma([sk[0] as f64, sk[1] as f64, sk[2] as f64]);
            for y in 0..mr.h {
                for x in 0..mr.w {
                    let (xx, yy) = (mr.x0 + x, mr.y0 + y);
                    if fin.op(xx, yy) && fin.l(xx, yy) < skl - 30.0 {
                        put(&mut src, xx, yy, sk);
                    }
                }
            }
            let ww = mr.w.max(3 * s);
            let x0 = mr.x0 + ((mr.w - ww) >> 1);
            let cw = (ww - 1) as f64 / 2.0;
            let ym = mr.y0 + ((mr.h - 1) >> 1);
            for i in 0..ww {
                let e = if cw > 0.0 { (i as f64 - cw).abs() / cw } else { 0.0 };
                let d = if e > 0.6 { s } else { 0 };
                let yy = if m == "smile" { ym - d } else { ym - s + d };
                for t in 0..s {
                    put(&mut src, x0 + i, yy + t, mdk);
                }
            }
        }
        (Some(_), Some(mr)) => {
            for y in 0..mr.h {
                for x in 0..mr.w {
                    let inside = mr.w > 2 && mr.h > 2 && x > 0 && x < mr.w - 1 && y > 0 && y < mr.h - 1;
                    put(&mut src, mr.x0 + x, mr.y0 + y, if inside { idk } else { mdk });
                }
            }
        }
        _ => {}
    }
    let mut out = vec![CLEAR; w * h];
    let mut ids = vec![0u8; w * h];
    let rot_j = fr.rot.as_ref().is_some_and(|m| !m.is_empty()).then(|| bone_defs(r));
    let under_m: HashMap<usize, Px> = r.under.iter().copied().collect();
    for part in ORDER {
        let pi = part_id(part);
        let o = off(fr, part, s);
        let mut ch = vec![];
        if let Some(rj) = &rot_j {
            let mut p = Some(part);
            while let Some(q) = p {
                if fr.rot_of(q) != 0.0 && rj.contains_key(q) {
                    ch.push(q);
                }
                p = parent(q);
            }
        }
        if !ch.is_empty() {
            let rj = rot_j.as_ref().unwrap();
            let r2: Vec<[f64; 4]> = ch
                .iter()
                .rev()
                .map(|p| {
                    let th = -fr.rot_of(p).to_radians();
                    [th.cos(), th.sin(), rj[p].j[0], rj[p].j[1]]
                })
                .collect();
            for y in 0..hi {
                for x in 0..wi {
                    let (mut px, mut py) = ((x - o[0]) as f64 + 0.5, (y - o[1]) as f64 + 0.5);
                    for [cs, sn, jx, jy] in &r2 {
                        let (dx, dy) = (px - jx, py - jy);
                        px = jx + dx * cs - dy * sn;
                        py = jy + dx * sn + dy * cs;
                    }
                    let (sx, sy) = (px.floor() as i32, py.floor() as i32);
                    if sx < 0 || sy < 0 || sx >= wi || sy >= hi {
                        continue;
                    }
                    let i = (sy * wi + sx) as usize;
                    let j = (y * wi + x) as usize;
                    if part == "body" {
                        if let Some(c) = under_m.get(&i) {
                            out[j] = *c;
                            ids[j] = pi;
                            continue;
                        }
                    }
                    if r.pm[i] != pi || src[i][3] == 0 {
                        continue;
                    }
                    out[j] = src[i];
                    ids[j] = pi;
                }
            }
            continue;
        }
        if part == "body" {
            for (i, c) in &r.under {
                let (x, y) = ((*i % w) as i32 + o[0], (*i / w) as i32 + o[1]);
                if x < 0 || y < 0 || x >= wi || y >= hi {
                    continue;
                }
                let j = (y * wi + x) as usize;
                out[j] = *c;
                ids[j] = pi;
            }
        }
        for i in 0..w * h {
            if r.pm[i] != pi || src[i][3] == 0 {
                continue;
            }
            let (x, y) = ((i % w) as i32 + o[0], (i / w) as i32 + o[1]);
            if x < 0 || y < 0 || x >= wi || y >= hi {
                continue;
            }
            let j = (y * wi + x) as usize;
            out[j] = src[i];
            ids[j] = pi;
        }
    }
    // 장마다 손본 칸
    if let Some(pd) = &fr.px {
        let bi = part_id("body");
        for (i, c) in scale_cells(pd, w, h, true) {
            match c {
                Some(c) => {
                    out[i] = c;
                    if ids[i] == 0 {
                        ids[i] = bi;
                    }
                }
                None => {
                    out[i] = CLEAR;
                    ids[i] = 0;
                }
            }
        }
    }
    vec_frame(r, fr, &mut out, &mut ids);
    (out, ids)
}

/// 동작 파츠 벡터 레이어를 장 변형만큼 더 옮겨 다시 찍어 얹어요(웹 vecFrame)
fn vec_frame(r: &Prep, fr: &Frame, out: &mut [Px], ids: &mut [u8]) {
    let (w, h) = (r.w, r.h);
    let s = sc(w, h);
    for l in &r.vl {
        let mut ex = fr.vx.as_ref().and_then(|m| m.get(&l.v.id)).copied().unwrap_or_default();
        let part = if PARTS.contains(&l.v.vpart.as_str()) { l.v.vpart.as_str() } else { "" };
        if !part.is_empty() {
            let o = off(fr, part, s);
            ex.tx += o[0] as f64;
            ex.ty += o[1] as f64;
        }
        let d = crate::vector::raster(&l.v, Some(&ex), w, h);
        let cells: Vec<(usize, Px)> = if crate::layers::mods_on(&l.mods) {
            let mut buf = vec![CLEAR; w * h];
            for (i, c) in &d {
                buf[*i] = *c;
            }
            crate::layers::apply_mods(&mut buf, w, h, &l.mods);
            buf.into_iter().enumerate().filter(|(_, c)| c[3] != 0).collect()
        } else {
            d.into_iter().collect()
        };
        let pi = part_id(if part.is_empty() { "body" } else { part });
        let back = l.v.vz == "back";
        for (i, c) in cells {
            if c[3] == 0 || (back && out[i][3] != 0) {
                continue;
            }
            out[i] = [c[0], c[1], c[2], 255];
            ids[i] = pi;
        }
    }
}

/// 칸 데이터를 지금 크기로(배율). keep_erase 면 "" (지운 칸)도 None 으로 돌려줘요.
pub fn scale_cells(pd: &CellData, w: usize, h: usize, keep_erase: bool) -> Vec<(usize, Option<Px>)> {
    let n = w.max(h) as f64;
    let f = n / pd.n.max(1) as f64;
    let u = f.max(1.0) as i32;
    let mut out = vec![];
    for (k, c) in &pd.d {
        let mut it = k.split(',').map(|v| v.parse::<i32>().unwrap_or(-1));
        let (Some(x0), Some(y0)) = (it.next(), it.next()) else { continue };
        let cc = if c.is_empty() { None } else { unhex(c) };
        if cc.is_none() && !keep_erase {
            continue;
        }
        for a in 0..u {
            for b in 0..u {
                let x = (x0 as f64 * f).floor() as i32 + b;
                let y = (y0 as f64 * f).floor() as i32 + a;
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                out.push((y as usize * w + x as usize, cc));
            }
        }
    }
    out
}

/// 벡터 동작 레이어 칸(저장한 크기 n → 지금 크기)
pub fn vec_paths(pd: &CellData, w: usize, h: usize) -> Vec<crate::vector::VPath> {
    let f = w.max(h) as f64 / pd.n.max(1) as f64;
    let mut ps = pd.paths.clone().unwrap_or_default();
    if f != 1.0 {
        for p in &mut ps {
            for a in p.pts.iter_mut().chain(p.holes.iter_mut().flatten()) {
                *a = crate::vector::Anchor { x: a.x * f, y: a.y * f, i: [a.i[0] * f, a.i[1] * f], o: [a.o[0] * f, a.o[1] * f] };
            }
        }
    }
    ps
}
pub fn vec_cells(pd: &CellData, w: usize, h: usize) -> Vec<(usize, Px)> {
    crate::vector::raster_paths(&vec_paths(pd, w, h), &crate::vector::Mat::ident(), w, h).into_iter().collect()
}

/// 동작 레이어 겹치기
fn al_compose(a: &Anim, fr: &Frame, px: Vec<Px>, ids: Vec<u8>, w: usize, h: usize) -> (Vec<Px>, Vec<u8>) {
    let l = a.layers();
    if l.len() == 1 && l[0].vis && l[0].op >= 1.0 && !crate::layers::mods_on(&l[0].mods) {
        return (px, ids);
    }
    let mut out = vec![[0u8; 4]; w * h];
    let mut oid = vec![0u8; w * h];
    let mut acc = vec![[0f64; 4]; w * h];
    let mut over = |i: usize, c: Px, al: f64, id: u8, acc: &mut Vec<[f64; 4]>| {
        if al <= 0.0 {
            return;
        }
        let q = &mut acc[i];
        let da = q[3];
        let oa = al + da * (1.0 - al);
        for k in 0..3 {
            q[k] = ((c[k] as f64 * al + q[k] * da * (1.0 - al)) / oa).round();
        }
        q[3] = (oa * 255.0).round() / 255.0;
        if al >= 0.5 || oid[i] == 0 {
            oid[i] = id;
        }
    };
    for ly in &l {
        if !ly.vis {
            continue;
        }
        let on = crate::layers::mods_on(&ly.mods);
        if ly.id == "char" {
            let src: std::borrow::Cow<[Px]> = if on {
                let mut b = px.clone();
                crate::layers::apply_mods(&mut b, w, h, &ly.mods);
                b.into()
            } else {
                (&px[..]).into()
            };
            for i in 0..w * h {
                if src[i][3] != 0 {
                    over(i, src[i], src[i][3] as f64 / 255.0 * ly.op, ids[i], &mut acc);
                }
            }
            continue;
        }
        let data = if ly.sh {
            a.ly_d.get(&ly.id)
        } else {
            fr.ly.as_ref().and_then(|m| m.get(&ly.id))
        };
        let cells: Vec<(usize, Px)> = match data {
            Some(pd) if ly.is_vec() => vec_cells(pd, w, h),
            Some(pd) => scale_cells(pd, w, h, false).into_iter().filter_map(|(i, c)| c.map(|c| (i, c))).collect(),
            None => vec![],
        };
        if on {
            let mut b = vec![[0u8; 4]; w * h];
            for (i, c) in cells {
                if i < w * h {
                    b[i] = c;
                }
            }
            crate::layers::apply_mods(&mut b, w, h, &ly.mods);
            for (i, c) in b.into_iter().enumerate() {
                if c[3] != 0 {
                    over(i, c, ly.op * c[3] as f64 / 255.0, 0, &mut acc);
                }
            }
        } else {
            for (i, c) in cells {
                over(i, c, ly.op * c[3] as f64 / 255.0, 0, &mut acc);
            }
        }
    }
    for i in 0..w * h {
        let q = acc[i];
        out[i] = [q[0] as u8, q[1] as u8, q[2] as u8, (q[3] * 255.0).round() as u8];
    }
    (out, oid)
}

/// 여백을 둔 완성 장
pub struct Comp {
    pub px: Vec<Px>,
    pub ids: Vec<u8>,
    pub vw: usize,
    pub vh: usize,
    pub m: i32,
}

pub fn composite(r: &Prep, a: &Anim, fr: &Frame, with_fx: bool) -> Comp {
    let (w, h) = (r.w, r.h);
    let s = sc(w, h);
    let m = 6 * s;
    let (vw, vh) = (w + 2 * m as usize, h + 2 * m as usize);
    let (bpx, bids) = build_frame(r, a, fr);
    let rt = fr.root.unwrap_or([0.0, 0.0]);
    let ox = m + jr(rt[0] * s as f64);
    let oy = m + jr(rt[1] * s as f64);
    let mut out = vec![CLEAR; vw * vh];
    let mut oid = vec![0u8; vw * vh];
    for i in 0..w * h {
        if bpx[i][3] == 0 {
            continue;
        }
        let (x, y) = (ox + (i % w) as i32, oy + (i / w) as i32);
        if x < 0 || y < 0 || x >= vw as i32 || y >= vh as i32 {
            continue;
        }
        let j = y as usize * vw + x as usize;
        out[j] = bpx[i];
        oid[j] = bids[i];
    }
    if let (true, Some(f)) = (with_fx, fr.fx.as_deref().and_then(fx)) {
        if r.hx1 >= 0 {
            let u = f.k * s;
            let c = unhex(f.c).unwrap();
            let x0 = ox + r.hx1 + f.at[0] * s;
            let y0 = oy + r.hy0 + f.at[1] * s;
            for (yy, row) in f.p.iter().enumerate() {
                for (xx, ch) in row.chars().enumerate() {
                    if ch != 'X' {
                        continue;
                    }
                    for a in 0..u {
                        for b in 0..u {
                            let x = x0 + xx as i32 * u + b;
                            let y = y0 + yy as i32 * u + a;
                            if x < 0 || y < 0 || x >= vw as i32 || y >= vh as i32 {
                                continue;
                            }
                            let j = y as usize * vw + x as usize;
                            out[j] = c;
                            oid[j] = FXID;
                        }
                    }
                }
            }
        }
    }
    Comp {
        px: out,
        ids: oid,
        vw,
        vh,
        m,
    }
}

/// 발밑 그림자 (x, y, w, h) — 여백 포함 좌표
pub fn shadow_rect(r: &Prep, fr: &Frame, m: i32) -> Option<(i32, i32, i32, i32)> {
    if r.fy < 0 {
        return None;
    }
    let s = sc(r.w, r.h);
    let rt = fr.root.unwrap_or([0.0, 0.0]);
    let sh = ((-rt[1] * s as f64 / 2.0).floor() as i32).max(0);
    let w = r.fx1 - r.fx0 + 1 - 2 * sh;
    (w > 0).then(|| (m + r.fx0 + sh + jr(rt[0] * s as f64), m + r.fy + 1, w, s))
}

/// 관절 자리(여백 포함 좌표)
pub fn joint_pos(r: &Prep, fr: &Frame, m: i32, part: &str, pt0: [f64; 2], defs: &HashMap<&'static str, Bone>) -> [f64; 2] {
    let s = sc(r.w, r.h);
    let rt = fr.root.unwrap_or([0.0, 0.0]);
    let o = off(fr, part, s);
    let pt = chain_pt(fr, defs, part, pt0);
    [
        (m + jr(rt[0] * s as f64) + o[0]) as f64 + pt[0],
        (m + jr(rt[1] * s as f64) + o[1]) as f64 + pt[1],
    ]
}

/// 이 장(A)과 다음 장(B) 사이 중간 장 n개
pub fn tween(a: &Frame, b: &Frame, n: usize) -> (u32, Vec<Frame>) {
    let dd = ((a.d as f64 / (n + 1) as f64 / 10.0).round() as u32 * 10).max(40);
    let mut ins = vec![];
    for q in 1..=n {
        let t = q as f64 / (n + 1) as f64;
        let mut f = a.clone();
        f.px = None;
        f.d = dd;
        for k in OFFKEYS {
            let va = a.off(k).unwrap_or([0.0, 0.0]);
            let vb = b.off(k).unwrap_or([0.0, 0.0]);
            f.set_off(k, [va[0] + (vb[0] - va[0]) * t, va[1] + (vb[1] - va[1]) * t]);
        }
        f.rot = None;
        for part in BONE_PARTS {
            let (ra, rb) = (a.rot_of(part), b.rot_of(part));
            f.set_rot(part, ra + (rb - ra) * t);
        }
        ins.push(f);
    }
    (dd, ins)
}

/// 동작 파일(.dotanim.json)
#[derive(Serialize, Deserialize)]
pub struct AnimFile {
    #[serde(rename = "type")]
    pub kind: String,
    pub v: u32,
    pub n: usize,
    pub anim: Anim,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 간단한 2등신: 머리 상자 + 몸 + 팔 두 개 + 다리 두 개
    fn doll() -> (usize, usize, Vec<Px>) {
        let (w, h) = (32, 32);
        let mut px = vec![CLEAR; w * h];
        let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize, c: Px| {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    px[y * w + x] = c;
                }
            }
        };
        let skin = [250, 210, 180, 255];
        fill(8, 2, 23, 15, skin); // 머리
        fill(11, 7, 12, 8, [20, 20, 20, 255]); // 눈
        fill(19, 7, 20, 8, [20, 20, 20, 255]);
        fill(12, 16, 19, 24, [60, 90, 200, 255]); // 몸
        fill(7, 17, 9, 22, skin); // 팔
        fill(22, 17, 24, 22, skin);
        fill(12, 25, 14, 30, [80, 60, 40, 255]); // 다리
        fill(17, 25, 19, 30, [80, 60, 40, 255]);
        (w, h, px)
    }

    #[test]
    fn parts_found() {
        let (w, h, px) = doll();
        let r = ensure_rig(&px, w, h, None);
        assert!(r.rig.neck >= 14 && r.rig.neck <= 17, "neck {}", r.rig.neck);
        assert!(r.cnt[part_id("armL") as usize - 1] > 0);
        assert!(r.cnt[part_id("legR") as usize - 1] > 0);
        assert!(r.rig.eye_r[0].is_some());
    }

    #[test]
    fn frames_move_and_roundtrip() {
        let (w, h, px) = doll();
        let r = ensure_rig(&px, w, h, None);
        let anims = def_anims();
        assert_eq!(anims.len(), 5);
        let a = &anims[1];
        let c0 = composite(&r, a, &a.frames[0], true);
        let c1 = composite(&r, a, &a.frames[1], true);
        assert_eq!(c0.vw, 32 + 12);
        assert_ne!(c0.px, c1.px);
        let j = serde_json::to_string(&anims).unwrap();
        let back: Vec<Anim> = serde_json::from_str(&j).unwrap();
        assert_eq!(back, anims);
        let mut f = Frame::default();
        f.set_rot("armL", 22.0);
        assert_eq!(f.rot_of("armL"), 15.0);
        let c2 = composite(&r, a, &f, true);
        assert!(c2.px.iter().filter(|p| p[3] > 0).count() > 100);
    }
}
