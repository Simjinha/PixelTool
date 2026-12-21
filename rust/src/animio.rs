//! 애니메이션 내보내기(웹 asave.js, view.js 시트, gifzip.js): GIF, 가로 줄 PNG, 스프라이트 시트 PNG+JSON, 동작 파일, ZIP.

use crate::anim::{self, Anim, AnimFile, Prep};
use crate::color::{Px, CLEAR};
use crate::doc::encode_png;
use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame as GFrame, RgbaImage};
use serde_json::json;

/// 장마다 완성 그림(여백 포함)
pub fn frames_of(r: &Prep, a: &Anim) -> (usize, usize, Vec<(Vec<Px>, u32)>) {
    let mut out = vec![];
    let (mut vw, mut vh) = (0, 0);
    for fr in &a.frames {
        let c = anim::composite(r, a, fr, true);
        vw = c.vw;
        vh = c.vh;
        out.push((c.px, fr.d));
    }
    (vw, vh, out)
}

pub fn scale_px(w: usize, h: usize, px: &[Px], k: usize) -> Vec<Px> {
    if k <= 1 {
        return px.to_vec();
    }
    let (nw, nh) = (w * k, h * k);
    let mut o = vec![CLEAR; nw * nh];
    for y in 0..nh {
        for x in 0..nw {
            o[y * nw + x] = px[(y / k) * w + x / k];
        }
    }
    o
}

fn flat(px: &[Px]) -> Vec<u8> {
    px.iter().flat_map(|p| p.iter().copied()).collect()
}

pub fn gif_bytes(r: &Prep, a: &Anim, k: usize) -> Result<Vec<u8>, String> {
    let (vw, vh, fs) = frames_of(r, a);
    let fs: Vec<(Vec<Px>, u32)> = fs.into_iter().map(|(px, d)| (scale_px(vw, vh, &px, k), d)).collect();
    gif_frames(vw * k, vh * k, &fs)
}

/// 장들(같은 크기) → 계속 도는 GIF
pub fn gif_frames(w: usize, h: usize, fs: &[(Vec<Px>, u32)]) -> Result<Vec<u8>, String> {
    let mut buf = vec![];
    {
        let mut enc = GifEncoder::new_with_speed(&mut buf, 10);
        enc.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
        for (px, d) in fs {
            let img = RgbaImage::from_raw(w as u32, h as u32, flat(px)).ok_or("그림 크기 오류")?;
            enc.encode_frame(GFrame::from_parts(img, 0, 0, Delay::from_numer_denom_ms(*d, 1)))
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(buf)
}

/// 가로 한 줄로 이어 붙인 PNG
pub fn strip_png(r: &Prep, a: &Anim, k: usize) -> Result<Vec<u8>, String> {
    let (vw, vh, fs) = frames_of(r, a);
    let w = vw * fs.len();
    let mut px = vec![CLEAR; w * vh];
    for (c, (f, _)) in fs.iter().enumerate() {
        for y in 0..vh {
            px[y * w + c * vw..y * w + c * vw + vw].copy_from_slice(&f[y * vw..(y + 1) * vw]);
        }
    }
    let big = scale_px(w, vh, &px, k);
    encode_png(w * k, vh * k, &flat(&big))
}

pub fn anim_file(a: &Anim, n: usize) -> String {
    serde_json::to_string(&AnimFile {
        kind: "dot-anim".into(),
        v: 1,
        n,
        anim: a.clone(),
    })
    .unwrap_or_default()
}

/// 스프라이트 시트: 동작마다 한 줄. baked = 여백·위치·효과까지 구워 넣기
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
    pub json: String,
}

pub fn sheet(r: &Prep, anims: &[Anim], baked: bool, img_name: &str) -> Sheet {
    let s = anim::sc(r.w, r.h);
    let m = 6 * s as usize;
    let (cw, ch) = if baked { (r.w + 2 * m, r.h + 2 * m) } else { (r.w, r.h) };
    let cols = anims.iter().map(|a| a.frames.len()).max().unwrap_or(1);
    let (w, h) = (cols * cw, anims.len().max(1) * ch);
    let mut px = vec![CLEAR; w * h];
    let mut frames = vec![];
    let mut tags = vec![];
    let mut extra = vec![];
    for (row, a) in anims.iter().enumerate() {
        let from = frames.len();
        for (c, fr) in a.frames.iter().enumerate() {
            let img = if baked {
                anim::composite(r, a, fr, true).px
            } else {
                anim::build_frame(r, a, fr).0
            };
            for y in 0..ch {
                let d = (row * ch + y) * w + c * cw;
                px[d..d + cw].copy_from_slice(&img[y * cw..(y + 1) * cw]);
            }
            frames.push(json!({"filename": format!("{} {}", a.id, c), "frame": {"x": c*cw, "y": row*ch, "w": cw, "h": ch},
                "rotated": false, "trimmed": false, "spriteSourceSize": {"x":0,"y":0,"w":cw,"h":ch}, "sourceSize": {"w":cw,"h":ch}, "duration": fr.d}));
            let rt = fr.root.unwrap_or([0.0, 0.0]);
            extra.push(json!({"root": [rt[0]*s as f64, rt[1]*s as f64], "fx": fr.fx}));
        }
        tags.push(json!({"name": a.id, "from": from, "to": frames.len() as i64 - 1, "direction": "forward"}));
    }
    let mm = if baked { m } else { 0 };
    let pv = [mm as f64 + (r.fx0 + r.fx1 + 1) as f64 / 2.0, (mm as i32 + r.fy + 1) as f64];
    let mut dot = json!({"size": r.w.max(r.h), "w": r.w, "h": r.h, "cell": cw, "cellH": ch, "margin": mm, "baked": baked, "pivot": pv,
        "loops": anims.iter().map(|a| (a.id.clone(), json!(a.looped))).collect::<serde_json::Map<_,_>>(),
        "names": anims.iter().map(|a| (a.id.clone(), json!(a.name))).collect::<serde_json::Map<_,_>>()});
    if !baked {
        dot["frameData"] = json!(extra);
    }
    let meta = json!({"app": "dot-gongbang", "version": "1", "image": img_name, "format": "RGBA8888", "size": {"w": w, "h": h},
        "scale": "1", "frameTags": tags, "layers": [], "slices": [], "dot": dot});
    let fl: Vec<String> = frames.iter().map(|f| format!("    {f}")).collect();
    let json = format!(
        "{{\n  \"frames\": [\n{}\n  ],\n  \"meta\": {}\n}}\n",
        fl.join(",\n"),
        serde_json::to_string_pretty(&meta).unwrap_or_default().replace('\n', "\n  ")
    );
    Sheet { w, h, px, json }
}

pub fn sheet_png(s: &Sheet, k: usize) -> Result<Vec<u8>, String> {
    encode_png(s.w * k, s.h * k, &flat(&scale_px(s.w, s.h, &s.px, k)))
}

// ---------- ZIP(압축 없이 담기) ----------
fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut c = 0xFFFFFFFFu32;
    for b in data {
        c = table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFFFFFF
}

pub fn make_zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![];
    let mut central = vec![];
    for (name, data) in files {
        let nb = name.as_bytes();
        let crc = crc32(data);
        let off = out.len() as u32;
        let hdr = |v: &mut Vec<u8>, central: bool| {
            v.extend_from_slice(if central { &[0x50, 0x4b, 1, 2] } else { &[0x50, 0x4b, 3, 4] });
            if central {
                v.extend_from_slice(&20u16.to_le_bytes());
            }
            v.extend_from_slice(&20u16.to_le_bytes()); // 필요한 버전
            v.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 이름
            v.extend_from_slice(&0u16.to_le_bytes()); // 압축 없음
            v.extend_from_slice(&0u16.to_le_bytes()); // 시각
            v.extend_from_slice(&0x21u16.to_le_bytes()); // 날짜 1980-01-01
            v.extend_from_slice(&crc.to_le_bytes());
            v.extend_from_slice(&(data.len() as u32).to_le_bytes());
            v.extend_from_slice(&(data.len() as u32).to_le_bytes());
            v.extend_from_slice(&(nb.len() as u16).to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes());
            if central {
                v.extend_from_slice(&[0; 8]); // 설명 길이, 디스크, 내부 속성
                v.extend_from_slice(&0u32.to_le_bytes()); // 외부 속성
                v.extend_from_slice(&off.to_le_bytes());
            }
            v.extend_from_slice(nb);
        };
        hdr(&mut out, false);
        out.extend_from_slice(data);
        hdr(&mut central, true);
    }
    let cd_off = out.len() as u32;
    let cd_len = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&[0x50, 0x4b, 5, 6, 0, 0, 0, 0]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_len.to_le_bytes());
    out.extend_from_slice(&cd_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

pub fn safe_name(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if t.is_empty() {
        "anim".into()
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_known() {
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
    }

    #[test]
    fn gif_and_sheet() {
        let (w, h) = (32, 32);
        let mut px = vec![CLEAR; w * h];
        for y in 4..28 {
            for x in 10..22 {
                px[y * w + x] = [200, 100, 50, 255];
            }
        }
        let r = anim::ensure_rig(&px, w, h, None);
        let a = &anim::def_anims()[1];
        let g = gif_bytes(&r, a, 2).unwrap();
        assert_eq!(&g[0..6], b"GIF89a");
        let s = sheet(&r, &anim::def_anims(), true, "x.png");
        assert_eq!(s.w, 7 * 44);
        assert!(serde_json::from_str::<serde_json::Value>(&s.json).is_ok());
        assert!(strip_png(&r, a, 1).is_ok());
    }

    #[test]
    fn zip_layout() {
        let z = make_zip(&[("a.txt".into(), b"hi".to_vec())]);
        assert_eq!(&z[0..4], &[0x50, 0x4b, 3, 4]);
        assert_eq!(&z[z.len() - 22..z.len() - 18], &[0x50, 0x4b, 5, 6]);
    }
}

/// 도트 그림 JSON(웹 spriteJSON): 팔레트 + 칸마다 팔레트 번호(-1 = 빈칸)
pub fn sprite_json(name: &str, w: usize, h: usize, px: &[Px]) -> String {
    let mut pal: Vec<String> = vec![];
    let mut idx = std::collections::HashMap::new();
    let mut rows = vec![];
    for y in 0..h {
        let mut r = vec![];
        for x in 0..w {
            let c = px[y * w + x];
            if c[3] == 0 {
                r.push(-1i64);
                continue;
            }
            let hx = crate::color::hex(c);
            let j = *idx.entry(hx.clone()).or_insert_with(|| {
                pal.push(hx);
                pal.len() - 1
            });
            r.push(j as i64);
        }
        rows.push(serde_json::to_string(&r).unwrap());
    }
    let size = if w == h { json!(w) } else { json!([w, h]) };
    format!(
        "{{\n  \"name\": {},\n  \"size\": {},\n  \"origin\": \"top-left\",\n  \"palette\": {},\n  \"pixels\": [\n{}\n  ]\n}}\n",
        serde_json::to_string(name).unwrap(),
        size,
        serde_json::to_string(&pal).unwrap(),
        rows.iter().map(|r| format!("    {r}")).collect::<Vec<_>>().join(",\n")
    )
}

/// 골격 JSON(웹 rigJSON): 부위 지도·눈·입·그리는 순서·동작 표
pub fn rig_json(r: &Prep, anims: &[Anim], fin: &[Px]) -> String {
    let (w, h) = (r.w, r.h);
    let n = w.max(h);
    let g = &r.rig;
    let (at, ab) = anim::arm_rows(g);
    let mut fx = serde_json::Map::new();
    for (k, _) in anim::FX_KEYS {
        if let Some(f) = anim::fx(k) {
            fx.insert(k.to_string(), json!({"c": f.c, "p": f.p, "at": f.at, "k": f.k}));
        }
    }
    let head = json!({
        "type": "chibi-2head",
        "size": if w == h { json!(n) } else { json!([w, h]) },
        "origin": "top-left",
        "unit": n as f64 / 32.0,
        "parts": anim::PARTS,
        "drawOrder": anim::ORDER,
        "guides": {"neck": g.neck, "hip": g.hip, "armL": g.arm_l, "armR": g.arm_r, "split": g.split,
                   "armTop": at, "armBottom": ab, "ear": g.ear, "earX": g.ear_x},
        "follow": {"earL": "head", "earR": "head"},
        "underArms": r.under.len(),
        "eyes": g.eyes.iter().map(|e| e.as_ref().map(|p| json!([p.x, p.y]))).collect::<Vec<_>>(),
        "eyeBoxes": r.eyes.iter().map(|b| b.map(|b| json!(b))).collect::<Vec<_>>(),
        "eyeRects": g.eye_r.iter().map(|e| e.as_ref().map(|q| json!([q.x0, q.y0, q.w, q.h]))).collect::<Vec<_>>(),
        "eyeLink": g.eye_link,
        "mouth": g.mouth.as_ref().map(|p| json!([p.x, p.y])),
        "mouthRect": g.mouth_r.as_ref().map(|q| json!([q.x0, q.y0, q.w, q.h])),
        "fx": fx,
    });
    let mut map = vec![];
    for y in 0..h {
        let mut s = String::new();
        for x in 0..w {
            let i = y * w + x;
            if fin[i][3] > 0 && r.pm[i] > 0 {
                s.push_str(&(r.pm[i] - 1).to_string());
            } else {
                s.push('.');
            }
        }
        map.push(format!("    \"{s}\""));
    }
    let an = anims
        .iter()
        .map(|a| {
            let fr = a.frames.iter().map(|f| format!("      {}", serde_json::to_string(f).unwrap())).collect::<Vec<_>>().join(",\n");
            format!(
                "    {}: {{\"name\": {}, \"loop\": {}, \"frames\": [\n{}\n    ]}}",
                serde_json::to_string(&a.id).unwrap(),
                serde_json::to_string(&a.name).unwrap(),
                a.looped,
                fr
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let t = serde_json::to_string_pretty(&head).unwrap();
    format!("{},\n  \"partMap\": [\n{}\n  ],\n  \"anims\": {{\n{}\n  }}\n}}\n", &t[..t.len() - 2], map.join(",\n"), an)
}
