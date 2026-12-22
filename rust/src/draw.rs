//! Claude 가 쓰는 명령(점·선·채우기·그림 보기)을 문서에 실행해요. 그린 것은 'Claude' 레이어에만 들어가요.

use crate::color::{self, Px, CLEAR};
use crate::doc::{encode_png, Document, Layer, Role};
use crate::link::Answer;
use crate::ops;
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub const LAYER: &str = "Claude";
/// 그림 보기 이미지의 긴 쪽 최대 픽셀
const VIEW_MAX: usize = 1024;
/// 한 명령이 칠할 수 있는 칸(겹치는 칸 포함)
const MAX_CELLS: i64 = 16_000_000;
const FAR: i32 = 10_000;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct View {
    x: Option<i32>,
    y: Option<i32>,
    w: Option<i32>,
    h: Option<i32>,
    cells: bool,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Dots {
    points: Vec<(i32, i32)>,
    color: Option<String>,
    rows: Vec<String>,
    colors: BTreeMap<String, String>,
    x: i32,
    y: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    points: Vec<(i32, i32)>,
    color: String,
    #[serde(default = "one")]
    size: i32,
}
fn one() -> i32 {
    1
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fill {
    x: i32,
    y: i32,
    color: String,
    #[serde(default)]
    tolerance: u8,
}

fn args<T: serde::de::DeserializeOwned>(v: &Value) -> Result<T, String> {
    let v = if v.is_null() { serde_json::json!({}) } else { v.clone() };
    serde_json::from_value(v).map_err(|e| format!("명령 값이 잘못됐어요: {e}"))
}

fn col(s: &str) -> Result<Px, String> {
    if s == "erase" {
        return Ok(CLEAR);
    }
    let h = s.strip_prefix('#').unwrap_or(s);
    if !matches!(h.len(), 6 | 8) {
        return Err(format!("색 '{s}'은(는) #rrggbb, #rrggbbaa, erase 중 하나로 쓰세요"));
    }
    color::unhex(h).ok_or_else(|| format!("색 '{s}'을(를) 읽지 못했어요"))
}

fn hexa(c: Px) -> String {
    if c[3] == 255 { color::hex(c) } else { format!("{}{:02x}", color::hex(c), c[3]) }
}

/// 그림을 바꾸는 명령인지(보기만 하는 명령은 어느 화면에서나 돼요)
pub fn edits(tool: &str) -> bool {
    tool != "view_canvas"
}

pub fn run(doc: &mut Document, tool: &str, a: &Value) -> Answer {
    let r = match tool {
        "view_canvas" => args(a).and_then(|v| view(doc, v)),
        "draw_dots" => args(a).and_then(|v| dots(doc, v)),
        "draw_line" => args(a).and_then(|v| line(doc, v)),
        "fill" => args(a).and_then(|v| fill(doc, v)),
        _ => Err(format!("모르는 명령이에요: {tool}. 도트 공방을 새 판으로 바꾸세요")),
    };
    r.unwrap_or_else(Answer::err)
}

fn dots(doc: &mut Document, d: Dots) -> Result<Answer, String> {
    let mut cells = vec![];
    if !d.points.is_empty() {
        let c = col(d.color.as_deref().ok_or("points 를 쓰려면 color 도 주세요")?)?;
        cells.extend(d.points.iter().map(|&(x, y)| (x, y, c)));
    }
    if !d.rows.is_empty() {
        let mut map = BTreeMap::new();
        for (k, v) in &d.colors {
            let mut ch = k.chars();
            let (Some(k), None) = (ch.next(), ch.next()) else { return Err(format!("colors 의 '{k}'은(는) 글자 하나여야 해요")) };
            map.insert(k, col(v)?);
        }
        for (dy, r) in d.rows.iter().enumerate() {
            for (dx, ch) in r.chars().enumerate() {
                let c = match map.get(&ch) {
                    Some(c) => *c,
                    None if ch == '.' || ch == ' ' => continue,
                    None => return Err(format!("rows 의 글자 '{ch}'에 맞는 색이 colors 에 없어요")),
                };
                cells.push((d.x.saturating_add(dx as i32), d.y.saturating_add(dy as i32), c));
            }
        }
    }
    if cells.is_empty() {
        return Err("찍을 점이 없어요. points 와 color, 또는 rows 와 colors 를 주세요".into());
    }
    paint(doc, "점", &cells)
}

fn line(doc: &mut Document, l: Line) -> Result<Answer, String> {
    let c = col(&l.color)?;
    if l.points.len() < 2 {
        return Err("points 에 점을 2개 이상 주세요".into());
    }
    if !(1..=64).contains(&l.size) {
        return Err("size 는 1~64예요".into());
    }
    if l.points.iter().any(|p| p.0.abs() > FAR || p.1.abs() > FAR) {
        return Err("점이 캔버스에서 너무 멀어요".into());
    }
    let len: i64 = l.points.windows(2).map(|p| (p[0].0 - p[1].0).abs().max((p[0].1 - p[1].1).abs()) as i64 + 1).sum();
    if len * (l.size as i64).pow(2) > MAX_CELLS {
        return Err("선이 너무 길고 굵어요. 나눠서 그으세요".into());
    }
    let mut st = vec![];
    for p in l.points.windows(2) {
        for (x, y) in ops::line(p[0].0, p[0].1, p[1].0, p[1].1) {
            ops::stamp(x, y, l.size, false, &mut st);
        }
    }
    let cells: Vec<_> = st.into_iter().map(|(x, y)| (x, y, c)).collect();
    paint(doc, "선", &cells)
}

fn fill(doc: &mut Document, f: Fill) -> Result<Answer, String> {
    let c = col(&f.color)?;
    let Some(i) = doc.idx(f.x, f.y) else { return Err(format!("({}, {})은 {}×{} 캔버스 밖이에요", f.x, f.y, doc.w, doc.h)) };
    let w = doc.w;
    let m = ops::region(&doc.composite(), w, doc.h, i % w, i / w, f.tolerance, true);
    let cells: Vec<_> = m.iter().enumerate().filter(|(_, on)| **on).map(|(j, _)| ((j % w) as i32, (j / w) as i32, c)).collect();
    paint(doc, "채우기", &cells)
}

/// 'Claude' 레이어에 칠해요(없으면 맨 위에 만들어요). 고른 레이어는 그대로 두고, 되돌리기 한 번으로 묶어요.
/// 다른 도구처럼 선택 영역과 빈칸 잠금을 지켜요.
fn paint(doc: &mut Document, what: &str, cells: &[(i32, i32, Px)]) -> Result<Answer, String> {
    let li = doc.layers.iter().rposition(|l| l.name == LAYER && l.role == Role::Normal && !l.is_vec());
    if let Some(l) = li.map(|i| &doc.layers[i]) {
        if !l.visible || l.group.is_some_and(|g| doc.groups.iter().any(|x| x.id == g && !x.visible)) {
            return Err(format!("'{LAYER}' 레이어가 숨겨져 있어서 그리지 않았어요. 사용자에게 눈 단추로 켜 달라고 하세요"));
        }
    }
    let lock = li.is_some_and(|i| doc.layers[i].alpha_lock);
    let mut px = li.map_or_else(|| vec![CLEAR; doc.w * doc.h], |i| doc.layers[i].px.to_vec());
    let (mut out, mut unsel, mut locked) = (0, 0, 0);
    for &(x, y, c) in cells {
        let Some(i) = doc.idx(x, y) else {
            out += 1;
            continue;
        };
        if !doc.in_sel(i) {
            unsel += 1;
        } else if !lock {
            px[i] = c;
        } else if px[i][3] == 0 || c[3] == 0 {
            locked += 1;
        } else {
            px[i] = [c[0], c[1], c[2], px[i][3]];
        }
    }
    let n = match li {
        Some(i) => px.iter().zip(doc.layers[i].px.iter()).filter(|(a, b)| a != b).count(),
        None => px.iter().filter(|p| **p != CLEAR).count(),
    };
    let mut text = if n > 0 { format!("{what}: {n}칸을 바꿨어요.") } else { format!("{what}: 바뀐 칸이 없어요.") };
    for (k, why) in [(out, "캔버스 밖"), (unsel, "사용자가 고른 선택 영역 밖"), (locked, "빈칸 잠금 때문")] {
        if k > 0 {
            text += &format!(" {why}이라 건너뛴 칸 {k}개.");
        }
    }
    if n > 0 {
        doc.commit_floating();
        doc.checkpoint(&format!("{LAYER} {what}"));
        let li = li.unwrap_or_else(|| {
            let at = doc.layers.iter().rposition(|l| l.role != Role::Outline).map_or(0, |i| i + 1);
            doc.layers.insert(at, Layer::new(LAYER, doc.w, doc.h));
            if doc.active >= at {
                doc.active += 1;
            }
            at
        });
        doc.layers[li].px = std::sync::Arc::new(px);
    }
    Ok(Answer { ok: true, text, png: None })
}

fn view(doc: &mut Document, v: View) -> Result<Answer, String> {
    if doc.outline_dirty {
        doc.refresh_outline();
    }
    let (cw, ch) = (doc.w as i32, doc.h as i32);
    let (x, y) = (v.x.unwrap_or(0).max(0), v.y.unwrap_or(0).max(0));
    if x >= cw || y >= ch {
        return Err(format!("볼 곳이 {cw}×{ch} 캔버스 밖이에요"));
    }
    let w = v.w.unwrap_or(cw).clamp(1, cw - x) as usize;
    let h = v.h.unwrap_or(ch).clamp(1, ch - y) as usize;
    let (x, y) = (x as usize, y as usize);
    let px = doc.composite_rect(x, y, x + w - 1, y + h - 1);

    let mut t = format!("캔버스 {cw}×{ch}칸.");
    if (w, h) != (doc.w, doc.h) {
        t += &format!(" 이미지는 ({x},{y})부터 {w}×{h}칸.");
    }
    let (png, scale, step) = picture(&px, x, y, w, h)?;
    if step > 1 {
        t += &format!(" {step}칸마다 1칸만 보여요(줄인 이미지). 자세히 보려면 x·y·w·h 로 일부만 보세요.");
    } else {
        t += &format!(" 1칸 = {scale}픽셀.");
        if scale >= 8 {
            t += " 파란 눈금선은 x·y가 8의 배수인 자리예요.";
        }
    }
    let names: Vec<String> = doc
        .layers
        .iter()
        .enumerate()
        .rev()
        .map(|(i, l)| format!("{}{}{}", l.name, if i == doc.active { "(고른 레이어)" } else { "" }, if l.visible { "" } else { "(숨김)" }))
        .collect();
    t += &format!("\n레이어(위부터): {}", names.join(", "));
    if let Some(s) = &doc.sel {
        t += &format!("\n선택 영역: ({},{})~({},{}) 안에만 칠해져요", s.x0, s.y0, s.x1, s.y1);
    }
    // 보이는 곳에서 많이 쓴 색부터
    let mut count: std::collections::HashMap<Px, usize> = Default::default();
    for p in px.iter().filter(|p| p[3] > 0) {
        *count.entry(*p).or_default() += 1;
    }
    let mut used: Vec<(Px, usize)> = count.into_iter().collect();
    used.sort_by_key(|(p, n)| (std::cmp::Reverse(*n), *p));
    let list: Vec<String> = used.iter().take(24).map(|(p, n)| format!("{}×{n}", hexa(*p))).collect();
    t += &if used.is_empty() { "\n아직 빈 그림이에요".into() } else { format!("\n색 {}가지: {}", used.len(), list.join(" ")) };
    if v.cells {
        t += &table(&px, w, h, &used)?;
    }
    Ok(Answer { ok: true, text: t, png: Some(base64::engine::general_purpose::STANDARD.encode(png)) })
}

/// 칸마다 글자 하나인 표(draw_dots 의 rows 와 같은 모양)
fn table(px: &[Px], w: usize, h: usize, used: &[(Px, usize)]) -> Result<String, String> {
    const KEYS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    if w * h > 4096 {
        return Err(format!("칸 표는 4096칸까지예요(지금 {}칸). x·y·w·h 로 좁히세요", w * h));
    }
    if used.len() > KEYS.len() {
        return Err(format!("색이 {}가지라 칸 표로 못 적어요({}가지까지). x·y·w·h 로 좁히세요", used.len(), KEYS.len()));
    }
    let key: std::collections::HashMap<Px, char> = used.iter().map(|u| u.0).zip(KEYS.chars()).collect();
    let mut t = String::from("\n칸 표(.은 빈칸):");
    for (p, c) in used.iter().map(|u| u.0).zip(KEYS.chars()) {
        t += &format!(" {c}={}", hexa(p));
    }
    for r in px.chunks(w) {
        t.push('\n');
        t.extend(r.iter().map(|p| key.get(p).copied().unwrap_or('.')));
    }
    Ok(t)
}

/// 확대한 PNG와 (칸 크기, 건너뛴 간격). 빈칸은 체크무늬로 비쳐 보여요.
fn picture(px: &[Px], x0: usize, y0: usize, w: usize, h: usize) -> Result<(Vec<u8>, usize, usize), String> {
    let m = w.max(h);
    let step = m.div_ceil(VIEW_MAX);
    let scale = (VIEW_MAX / m).clamp(1, 32);
    let (iw, ih) = (w.div_ceil(step) * scale, h.div_ceil(step) * scale);
    let mut out = Vec::with_capacity(iw * ih * 4);
    for py in 0..ih {
        for qx in 0..iw {
            let (cx, cy) = (qx / scale * step, py / scale * step);
            let p = px[cy * w + cx];
            let bg = if (qx * 2 / scale.max(2) + py * 2 / scale.max(2)) % 2 == 0 { 255 } else { 222 };
            let a = p[3] as u32;
            let mut c = [0, 1, 2].map(|k| ((p[k] as u32 * a + bg * (255 - a)) / 255) as u8);
            let edge = |q: usize, c0: usize| q % scale == 0 && (c0 + q / scale) % 8 == 0;
            if scale >= 8 && (edge(qx, x0) || edge(py, y0)) {
                c = [c[0] / 2 + 20, c[1] / 2 + 70, c[2] / 2 + 127];
            }
            out.extend([c[0], c[1], c[2], 255]);
        }
    }
    Ok((encode_png(iw, ih, &out)?, scale, step))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Selection;
    use serde_json::json;

    const RED: Px = [255, 0, 0, 255];

    fn ok(d: &mut Document, t: &str, a: Value) -> String {
        let r = run(d, t, &a);
        assert!(r.ok, "{}", r.text);
        r.text
    }

    #[test]
    fn draws_on_its_own_layer_and_one_undo_removes_it() {
        let mut d = Document::new(8, 8);
        ok(&mut d, "draw_dots", json!({"points": [[1, 1], [99, 0]], "color": "#ff0000"}));
        assert_eq!((d.layers.len(), d.active, d.undo.len()), (2, 0, 1));
        assert_eq!(d.layers[1].name, LAYER);
        assert_eq!(d.composite()[9], RED);
        assert!(d.layers[0].px.iter().all(|p| *p == CLEAR));
        // 두 번째부터는 같은 레이어
        ok(&mut d, "draw_line", json!({"points": [[0, 7], [7, 7]], "color": "#ff0000"}));
        assert_eq!(d.layers.len(), 2);
        assert!(d.composite()[56..].iter().all(|p| *p == RED));
        d.undo();
        d.undo();
        assert_eq!(d.layers.len(), 1);
    }

    #[test]
    fn nothing_changed_leaves_no_history() {
        let mut d = Document::new(4, 4);
        ok(&mut d, "draw_dots", json!({"points": [[0, 0]], "color": "erase"}));
        assert_eq!((d.layers.len(), d.undo.len(), d.dirty), (1, 0, false));
    }

    #[test]
    fn rows_and_cells_match() {
        let mut d = Document::new(4, 2);
        ok(&mut d, "draw_dots", json!({"rows": [".aa", "b"], "colors": {"a": "#ff0000", "b": "#00ff0080"}, "x": 1}));
        let t = ok(&mut d, "view_canvas", json!({"cells": true}));
        assert!(t.ends_with("a=#ff0000 b=#00ff0080\n..aa\n.b.."), "{t}");
        assert!(!run(&mut d, "draw_dots", &json!({"rows": ["z"], "colors": {}})).ok);
    }

    #[test]
    fn fill_stops_at_lines_on_other_layers_and_selection() {
        let mut d = Document::new(5, 5);
        for (x, y) in ops::rect(1, 1, 3, 3, false) {
            d.put(x, y, [0, 0, 0, 255]);
        }
        ok(&mut d, "fill", json!({"x": 2, "y": 2, "color": "#ff0000"}));
        assert_eq!(d.composite().iter().filter(|p| **p == RED).count(), 1);
        d.sel = Selection::rect(5, 5, 0, 0, 1, 0);
        let t = ok(&mut d, "fill", json!({"x": 0, "y": 0, "color": "#ff0000"}));
        assert!(t.contains("2칸") && t.contains("선택 영역 밖"), "{t}");
    }

    #[test]
    fn hidden_layer_and_bad_values_are_refused() {
        let mut d = Document::new(4, 4);
        ok(&mut d, "draw_dots", json!({"points": [[0, 0]], "color": "#ff0000"}));
        d.layers[1].visible = false;
        for (t, a) in [
            ("draw_dots", json!({"points": [[1, 0]], "color": "#ff0000"})),
            ("draw_dots", json!({"points": [[1, 0]], "color": "red"})),
            ("draw_dots", json!({})),
            ("draw_line", json!({"points": [[0, 0], [2000000000, 0]], "color": "#ff0000"})),
            ("fill", json!({"x": 4, "y": 0, "color": "#ff0000"})),
            ("view_canvas", json!({"x": 4})),
            ("nope", json!({})),
        ] {
            assert!(!run(&mut d, t, &a).ok, "{t}");
        }
        assert_eq!(d.undo.len(), 1);
    }

    #[test]
    fn view_sizes() {
        for (w, h, iw, ih) in [(32, 16, 1024, 512), (1, 1, 32, 32), (2000, 10, 1000, 5)] {
            let (png, ..) = picture(&vec![CLEAR; w * h], 0, 0, w, h).unwrap();
            let i = image::load_from_memory(&png).unwrap();
            assert_eq!((i.width(), i.height()), (iw, ih));
        }
    }
}
