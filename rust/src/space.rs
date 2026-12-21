//! 작업 공간(웹 space.js): 넓은 바닥 위에 보드(그림·동작·다른 작업·빈 텍스처·타일 레벨)를 놓고,
//! 슬라이스(내보낼 영역)와 타일(보드의 한 영역, 여러 장이면 애니메이션 타일)을 만들어요.
//! 좌표 단위는 픽셀. 보드는 월드 좌표 (x, y) 에 놓여요.

use crate::color::Px;
use base64::Engine;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod b64px {
    use super::*;
    pub fn serialize<S: Serializer>(v: &[Px], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&base64::engine::general_purpose::STANDARD.encode(v.iter().flatten().copied().collect::<Vec<u8>>()))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Px>, D::Error> {
        let s = String::deserialize(d)?;
        let raw = base64::engine::general_purpose::STANDARD.decode(s).map_err(serde::de::Error::custom)?;
        Ok(raw.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cam {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Default for Cam {
    fn default() -> Self {
        Self { x: -20.0, y: -20.0, z: 6.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapCell {
    pub x: i64,
    pub y: i64,
    pub t: String,
    #[serde(default)]
    pub rot: u32,
    #[serde(default)]
    pub fx: bool,
    #[serde(default = "one")]
    pub s: u32,
}
fn one() -> u32 {
    1
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapLayer {
    pub id: String,
    pub name: String,
    pub vis: bool,
    pub cells: Vec<MapCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    /// 지금 작업의 그림
    Cur,
    /// 지금 작업의 동작(장마다 재생)
    Anim { anim: String },
    /// 다른 작업 파일의 그림
    Work { path: String },
    /// 여기서 직접 그리는 빈 텍스처
    Pix {
        w: usize,
        h: usize,
        #[serde(with = "b64px")]
        px: Vec<Px>,
    },
    /// 타일 레벨
    Map { w: usize, h: usize, grid: usize, layers: Vec<MapLayer>, act: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub name: String,
    pub x: i64,
    pub y: i64,
    #[serde(flatten)]
    pub kind: Kind,
}
impl Board {
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            Kind::Cur => "그림",
            Kind::Anim { .. } => "동작",
            Kind::Work { .. } => "다른 작업",
            Kind::Pix { .. } => "텍스처",
            Kind::Map { .. } => "레벨",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slice {
    pub id: String,
    pub name: String,
    pub board: String,
    pub x: i64,
    pub y: i64,
    pub w: usize,
    pub h: usize,
    /// "png" | "gif" | "sheet"
    pub fmt: String,
    pub k: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TileSrc {
    pub board: String,
    pub x: i64,
    pub y: i64,
    pub w: usize,
    pub h: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub id: String,
    pub name: String,
    pub src: TileSrc,
    /// 가로로 이어진 장 수(1 = 그냥 타일)
    pub n: usize,
    /// 장마다 ms
    pub d: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Space {
    #[serde(default)]
    pub boards: Vec<Board>,
    #[serde(default)]
    pub slices: Vec<Slice>,
    #[serde(default)]
    pub tiles: Vec<Tile>,
    #[serde(default)]
    pub cam: Cam,
}
impl Space {
    pub fn is_empty(&self) -> bool {
        self.boards.is_empty() && self.slices.is_empty() && self.tiles.is_empty()
    }
    pub fn board(&self, id: &str) -> Option<&Board> {
        self.boards.iter().find(|b| b.id == id)
    }
    pub fn tile(&self, id: &str) -> Option<&Tile> {
        self.tiles.iter().find(|t| t.id == id)
    }
}

#[derive(Clone)]
pub struct Img {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
}

/// 보드 그림을 가져오는 곳(지금 작업·동작·다른 작업)
pub trait Source {
    fn cur(&self) -> Option<Img>;
    fn cur_size(&self) -> (usize, usize);
    /// 동작 id 의 시간 t(ms) 장
    fn anim(&self, id: &str, t: f64) -> Option<Img>;
    fn anim_size(&self) -> (usize, usize);
    /// 동작 장 [(시작 t, 길이)]
    fn anim_frames(&self, id: &str) -> Vec<(f64, f64)>;
    fn work(&self, path: &str) -> Option<Img>;
}

pub fn board_size(b: &Board, src: &dyn Source) -> (usize, usize) {
    match &b.kind {
        Kind::Pix { w, h, .. } | Kind::Map { w, h, .. } => (*w, *h),
        Kind::Cur => src.cur_size(),
        Kind::Anim { .. } => src.anim_size(),
        Kind::Work { path } => src.work(path).map_or((32, 32), |i| (i.w, i.h)),
    }
}

/// 시간 t(ms)의 보드 그림. 못 그리면 None. depth = 타일 안 타일 막기
pub fn board_px(sp: &Space, src: &dyn Source, b: &Board, t: f64, depth: u32) -> Option<Img> {
    match &b.kind {
        Kind::Cur => src.cur(),
        Kind::Anim { anim } => src.anim(anim, t),
        Kind::Work { path } => src.work(path),
        Kind::Pix { w, h, px } => Some(Img { w: *w, h: *h, px: px.clone() }),
        Kind::Map { .. } => Some(map_px(sp, src, b, t, depth)),
    }
}

/// 타일 그림(시간 t)
pub fn tile_px(sp: &Space, src: &dyn Source, tl: &Tile, t: f64, depth: u32) -> Option<Img> {
    if depth > 2 {
        return None;
    }
    let b = sp.board(&tl.src.board)?;
    let bb = board_px(sp, src, b, t, depth + 1)?;
    let k = if tl.n > 1 { ((t / tl.d.max(1) as f64).floor() as usize) % tl.n } else { 0 };
    let x0 = tl.src.x + (k * tl.src.w) as i64;
    let (w, h) = (tl.src.w, tl.src.h);
    let mut px = vec![[0u8; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let (xx, yy) = (x0 + x as i64, tl.src.y + y as i64);
            if xx < 0 || yy < 0 || xx as usize >= bb.w || yy as usize >= bb.h {
                continue;
            }
            px[y * w + x] = bb.px[yy as usize * bb.w + xx as usize];
        }
    }
    Some(Img { w, h, px })
}

pub fn scale_img(i: &Img, k: usize) -> Img {
    if k <= 1 {
        return i.clone();
    }
    let (w, h) = (i.w * k, i.h * k);
    let mut px = vec![[0u8; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            px[y * w + x] = i.px[(y / k) * i.w + x / k];
        }
    }
    Img { w, h, px }
}

/// 돌리기(90° 단위)·뒤집기·정수 배율 → 픽셀이 깨지지 않아요
pub fn xform_tile(p: &Img, rot: u32, fx: bool, s: u32) -> Img {
    let (mut w, mut h, mut px) = (p.w, p.h, p.px.clone());
    if fx {
        let mut o = px.clone();
        for y in 0..h {
            for x in 0..w {
                o[y * w + w - 1 - x] = px[y * w + x];
            }
        }
        px = o;
    }
    for _ in 0..(rot / 90) % 4 {
        let mut o = px.clone();
        for y in 0..h {
            for x in 0..w {
                o[x * h + (h - 1 - y)] = px[y * w + x];
            }
        }
        px = o;
        std::mem::swap(&mut w, &mut h);
    }
    scale_img(&Img { w, h, px }, s.clamp(1, 4) as usize)
}

pub fn map_px(sp: &Space, src: &dyn Source, b: &Board, t: f64, depth: u32) -> Img {
    let Kind::Map { w, h, grid, layers, .. } = &b.kind else { unreachable!() };
    let (w, h) = (*w, *h);
    let mut px = vec![[0u8; 4]; w * h];
    for l in layers {
        if !l.vis {
            continue;
        }
        for c in &l.cells {
            let Some(tl) = sp.tile(&c.t) else { continue };
            let Some(p0) = tile_px(sp, src, tl, t, depth) else { continue };
            let p = xform_tile(&p0, c.rot, c.fx, c.s);
            let (x0, y0) = (c.x * *grid as i64, c.y * *grid as i64);
            for y in 0..p.h {
                for x in 0..p.w {
                    let s = p.px[y * p.w + x];
                    if s[3] == 0 {
                        continue;
                    }
                    let (xx, yy) = (x0 + x as i64, y0 + y as i64);
                    if xx < 0 || yy < 0 || xx as usize >= w || yy as usize >= h {
                        continue;
                    }
                    let q = &mut px[yy as usize * w + xx as usize];
                    let a = s[3] as f64 / 255.0;
                    let da = q[3] as f64 / 255.0;
                    let oa = a + da * (1.0 - a);
                    for k in 0..3 {
                        q[k] = ((s[k] as f64 * a + q[k] as f64 * da * (1.0 - a)) / oa).round() as u8;
                    }
                    q[3] = (oa * 255.0).round() as u8;
                }
            }
        }
    }
    Img { w, h, px }
}

/// 보드가 움직이는지 → 장 목록 [(t, d)] (GIF·미리보기). 타일 주기는 최대 4초까지만 봐요.
pub fn board_frames(sp: &Space, src: &dyn Source, b: &Board, depth: u32) -> Vec<(f64, f64)> {
    match &b.kind {
        Kind::Anim { anim } => {
            let f = src.anim_frames(anim);
            if f.is_empty() {
                vec![(0.0, 100.0)]
            } else {
                f
            }
        }
        Kind::Map { layers, .. } if depth < 2 => {
            let mut per: Vec<u64> = vec![];
            for l in layers {
                for c in &l.cells {
                    let Some(tl) = sp.tile(&c.t) else { continue };
                    if tl.n > 1 {
                        per.push(tl.n as u64 * tl.d.max(1) as u64);
                    }
                    if let Some(sb) = sp.board(&tl.src.board) {
                        if !matches!(sb.kind, Kind::Map { .. }) {
                            let f = board_frames(sp, src, sb, depth + 1);
                            if f.len() > 1 {
                                let l = f[f.len() - 1];
                                per.push((l.0 + l.1) as u64);
                            }
                        }
                    }
                }
            }
            per.sort_unstable();
            per.dedup();
            if per.is_empty() {
                return vec![(0.0, 100.0)];
            }
            fn g(a: u64, b: u64) -> u64 {
                if b == 0 {
                    a
                } else {
                    g(b, a % b)
                }
            }
            let p = per.iter().copied().reduce(|a, b| 4000.min(a * b / g(a, b).max(1))).unwrap();
            let step = per.iter().map(|&p| p as f64 / 8.0).fold(100.0f64, f64::min).max(20.0);
            let mut fr = vec![];
            let mut t = 0.0;
            while t < p as f64 {
                fr.push((t, step));
                t += step;
            }
            fr
        }
        _ => vec![(0.0, 100.0)],
    }
}

pub fn slice_px(sp: &Space, src: &dyn Source, s: &Slice, t: f64) -> Option<Img> {
    let b = sp.board(&s.board)?;
    let p = board_px(sp, src, b, t, 0)?;
    let mut px = vec![[0u8; 4]; s.w * s.h];
    for y in 0..s.h {
        for x in 0..s.w {
            let (xx, yy) = (s.x + x as i64, s.y + y as i64);
            if xx < 0 || yy < 0 || xx as usize >= p.w || yy as usize >= p.h {
                continue;
            }
            px[y * s.w + x] = p.px[yy as usize * p.w + xx as usize];
        }
    }
    Some(Img { w: s.w, h: s.h, px })
}

/// 슬라이스 하나 → (파일 이름, 바이트)
pub fn slice_file(sp: &Space, src: &dyn Source, s: &Slice) -> Result<(String, Vec<u8>), String> {
    let b = sp.board(&s.board).ok_or("보드가 없어요")?;
    let k = s.k.max(1);
    let name = if s.name.is_empty() { "slice".to_string() } else { s.name.clone() };
    if board_px(sp, src, b, 0.0, 0).is_none() {
        return Err(format!("'{}': 보드 그림이 아직 없어요", s.name));
    }
    let fr = board_frames(sp, src, b, 0);
    let png = |i: &Img| crate::doc::encode_png(i.w, i.h, &i.px.iter().flatten().copied().collect::<Vec<u8>>());
    if s.fmt == "gif" {
        let frames: Vec<(Vec<Px>, u32)> = fr
            .iter()
            .map(|(t, d)| (scale_img(&slice_px(sp, src, s, *t).unwrap(), k).px, *d as u32))
            .collect();
        return Ok((format!("{name}.gif"), crate::animio::gif_frames(s.w * k, s.h * k, &frames)?));
    }
    if s.fmt == "sheet" && fr.len() > 1 {
        let w2 = s.w * fr.len();
        let mut px = vec![[0u8; 4]; w2 * s.h];
        for (i, (t, _)) in fr.iter().enumerate() {
            let p = slice_px(sp, src, s, *t).unwrap();
            for y in 0..s.h {
                px[y * w2 + i * s.w..y * w2 + (i + 1) * s.w].copy_from_slice(&p.px[y * s.w..(y + 1) * s.w]);
            }
        }
        return Ok((format!("{name}_sheet.png"), png(&scale_img(&Img { w: w2, h: s.h, px }, k))?));
    }
    Ok((format!("{name}.png"), png(&scale_img(&slice_px(sp, src, s, 0.0).unwrap(), k))?))
}

pub fn new_map(id: String, name: String, cw: usize, ch: usize, g: usize) -> Board {
    let ls: Vec<MapLayer> = ["배경", "바닥", "오브젝트"]
        .iter()
        .map(|n| MapLayer { id: crate::vector::new_id("m"), name: n.to_string(), vis: true, cells: vec![] })
        .collect();
    let act = Some(ls[1].id.clone());
    Board { id, name, x: 0, y: 0, kind: Kind::Map { w: cw * g, h: ch * g, grid: g, layers: ls, act } }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct S;
    impl Source for S {
        fn cur(&self) -> Option<Img> {
            Some(Img { w: 4, h: 2, px: (0..8).map(|i| [i as u8 * 10, 0, 0, 255]).collect() })
        }
        fn cur_size(&self) -> (usize, usize) {
            (4, 2)
        }
        fn anim(&self, _: &str, _: f64) -> Option<Img> {
            None
        }
        fn anim_size(&self) -> (usize, usize) {
            (1, 1)
        }
        fn anim_frames(&self, _: &str) -> Vec<(f64, f64)> {
            vec![]
        }
        fn work(&self, _: &str) -> Option<Img> {
            None
        }
    }

    #[test]
    fn tiles_and_map() {
        let mut sp = Space::default();
        sp.boards.push(Board { id: "b".into(), name: "그림".into(), x: 0, y: 0, kind: Kind::Cur });
        // 2장짜리 애니메이션 타일(2×2)
        sp.tiles.push(Tile { id: "t".into(), name: "t".into(), src: TileSrc { board: "b".into(), x: 0, y: 0, w: 2, h: 2 }, n: 2, d: 100 });
        let mut m = new_map("m".into(), "레벨".into(), 2, 1, 2);
        if let Kind::Map { layers, .. } = &mut m.kind {
            layers[1].cells.push(MapCell { x: 1, y: 0, t: "t".into(), rot: 90, fx: false, s: 1 });
        }
        sp.boards.push(m);
        let t0 = tile_px(&sp, &S, &sp.tiles[0], 0.0, 0).unwrap();
        let t1 = tile_px(&sp, &S, &sp.tiles[0], 150.0, 0).unwrap();
        assert_eq!(t0.px[0][0], 0);
        assert_eq!(t1.px[0][0], 20);
        let mp = board_px(&sp, &S, &sp.boards[1], 0.0, 0).unwrap();
        assert_eq!((mp.w, mp.h), (4, 2));
        // 90° 돌린 타일: 왼쪽 위 = 원래 왼쪽 아래
        assert_eq!(mp.px[2], [40, 0, 0, 255]);
        assert_eq!(board_frames(&sp, &S, &sp.boards[1], 0).len(), 8);
        let js = serde_json::to_string(&sp).unwrap();
        let back: Space = serde_json::from_str(&js).unwrap();
        assert_eq!(back, sp);
    }
}
