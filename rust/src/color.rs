//! 색 계산: 16진수, OKLab/OKLCh, 명암 단계, 팔레트 모음.
//! 웹 버전(core.js)의 lab / labRgb / labFit 와 같은 식이에요.

pub type Px = [u8; 4];

pub const CLEAR: Px = [0, 0, 0, 0];

pub fn hex(c: Px) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub fn unhex(s: &str) -> Option<Px> {
    let s = s.trim().trim_start_matches('#');
    if s.len() < 6 {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    let a = if s.len() >= 8 { p(6)? } else { 255 };
    Some([p(0)?, p(2)?, p(4)?, a])
}

fn lin(v: u8) -> f32 {
    let v = v as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn unlin(v: f32) -> u8 {
    let v = if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (255.0 * v.clamp(0.0, 1.0)).round() as u8
}

/// sRGB → OKLab [L, a, b]
pub fn lab(c: Px) -> [f32; 3] {
    let (r, g, b) = (lin(c[0]), lin(c[1]), lin(c[2]));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn lab_lin(l: f32, a: f32, b: f32) -> [f32; 3] {
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_,
        -1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_4 * s_,
        -0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_,
    ]
}

/// OKLab → sRGB (알파 255)
pub fn lab_rgb(l: f32, a: f32, b: f32) -> Px {
    let c = lab_lin(l, a, b);
    [unlin(c[0]), unlin(c[1]), unlin(c[2]), 255]
}

/// 화면에 나올 수 있는 색이 될 때까지 색 진하기(C)만 줄여요. 밝기·색조는 그대로.
pub fn lab_fit(l: f32, c: f32, h: f32) -> Px {
    let ok = |c: f32| {
        let v = lab_lin(l, c * h.cos(), c * h.sin());
        let e = 1e-4;
        v.iter().all(|x| *x >= -e && *x <= 1.0 + e)
    };
    let mut c = c;
    if !ok(c) {
        let (mut lo, mut hi) = (0.0, c);
        for _ in 0..14 {
            let mid = (lo + hi) / 2.0;
            if ok(mid) {
                lo = mid
            } else {
                hi = mid
            }
        }
        c = lo;
    }
    lab_rgb(l, c * h.cos(), c * h.sin())
}

pub fn lch(c: Px) -> [f32; 3] {
    let [l, a, b] = lab(c);
    [l, (a * a + b * b).sqrt(), b.atan2(a)]
}

/// 명암 단계: 가운데가 지금 색, 왼쪽은 어둡게(푸른 쪽으로 살짝), 오른쪽은 밝게(노란 쪽으로 살짝).
/// 어둡게는 색 진하기를 지키거나 조금 올려 탁해지지 않게, 밝게는 진하기를 조금 내려요.
pub fn ramp(c: Px, n: usize) -> Vec<Px> {
    let [l, ch, h] = lch(c);
    let cool = 264f32.to_radians(); // 푸른 쪽
    let warm = 90f32.to_radians(); // 노란 쪽
    let turn = |h: f32, to: f32, t: f32| {
        let mut d = to - h;
        while d > std::f32::consts::PI {
            d -= std::f32::consts::TAU
        }
        while d < -std::f32::consts::PI {
            d += std::f32::consts::TAU
        }
        h + d * t
    };
    let mut out = Vec::new();
    for i in (1..=n).rev() {
        let t = i as f32 / (n as f32 + 1.0);
        let nl = (l - 0.09 * i as f32).max(0.08);
        let nc = (ch * (1.0 + 0.08 * i as f32)).min(0.3);
        let nh = if ch < 0.02 { h } else { turn(h, cool, 0.12 * t * 2.0) };
        let mut p = lab_fit(nl, nc, nh);
        p[3] = c[3];
        out.push(p);
    }
    out.push(c);
    for i in 1..=n {
        let t = i as f32 / (n as f32 + 1.0);
        let nl = (l + 0.08 * i as f32).min(0.98);
        let nc = ch * (1.0 - 0.12 * i as f32).max(0.2);
        let nh = if ch < 0.02 { h } else { turn(h, warm, 0.10 * t * 2.0) };
        let mut p = lab_fit(nl, nc, nh);
        p[3] = c[3];
        out.push(p);
    }
    out
}

/// 한 단계 어둡게(-1) / 밝게(+1). 명암 붓에 써요.
pub fn shade_step(c: Px, dir: i32) -> Px {
    let r = ramp(c, 1);
    if dir < 0 {
        r[0]
    } else {
        r[2]
    }
}

pub struct Preset {
    pub name: &'static str,
    pub colors: &'static [&'static str],
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "PICO-8 16색",
        colors: &[
            "#000000", "#1d2b53", "#7e2553", "#008751", "#ab5236", "#5f574f", "#c2c3c7", "#fff1e8", "#ff004d", "#ffa300", "#ffec27",
            "#00e436", "#29adff", "#83769c", "#ff77a8", "#ffccaa",
        ],
    },
    Preset {
        name: "Sweetie 16색",
        colors: &[
            "#1a1c2c", "#5d275d", "#b13e53", "#ef7d57", "#ffcd75", "#a7f070", "#38b764", "#257179", "#29366f", "#3b5dc9", "#41a6f6",
            "#73eff7", "#f4f4f4", "#94b0c2", "#566c86", "#333c57",
        ],
    },
    Preset {
        name: "게임보이 4색",
        colors: &["#0f380f", "#306230", "#8bac0f", "#9bbc0f"],
    },
    Preset {
        name: "흑백 2색",
        colors: &["#29331f", "#c2cea3"],
    },
];

/// 위 색(top, 곧은 알파)을 아래 색(dst) 위에 얹어요. op = 레이어 불투명도(0~1).
pub fn over(dst: Px, top: Px, op: f32) -> Px {
    let ta = top[3] as f32 / 255.0 * op;
    if ta <= 0.0 {
        return dst;
    }
    let da = dst[3] as f32 / 255.0;
    let oa = ta + da * (1.0 - ta);
    if oa <= 0.0 {
        return CLEAR;
    }
    let mut o = [0u8; 4];
    for k in 0..3 {
        let v = (top[k] as f32 * ta + dst[k] as f32 * da * (1.0 - ta)) / oa;
        o[k] = v.round().clamp(0.0, 255.0) as u8;
    }
    o[3] = (oa * 255.0).round() as u8;
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lab_roundtrip() {
        for c in [[0, 0, 0, 255], [255, 255, 255, 255], [200, 30, 90, 255], [12, 180, 240, 255]] {
            let [l, a, b] = lab(c);
            let r = lab_rgb(l, a, b);
            for k in 0..3 {
                assert!((r[k] as i32 - c[k] as i32).abs() <= 1, "{c:?} -> {r:?}");
            }
        }
    }
    #[test]
    fn hex_roundtrip() {
        assert_eq!(unhex("#ff8000"), Some([255, 128, 0, 255]));
        assert_eq!(hex([255, 128, 0, 255]), "#ff8000");
    }
    #[test]
    fn ramp_orders_by_lightness() {
        let r = ramp([180, 90, 60, 255], 3);
        assert_eq!(r.len(), 7);
        for w in r.windows(2) {
            assert!(lab(w[0])[0] <= lab(w[1])[0] + 1e-3);
        }
    }
}

/// 실수 RGB(0~255, 반올림 없이) → OKLab, f64 (웹 core.js lab 과 같은 계산)
pub fn lab64(c: [f64; 3]) -> [f64; 3] {
    let lin = |v: f64| {
        let v = v / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(c[0]), lin(c[1]), lin(c[2]));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

fn lab_lin64(l: f64, a: f64, b: f64) -> [f64; 3] {
    let l_ = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m_ = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s_ = (l - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
    ]
}

/// OKLab → RGB 0~255 정수(웹 labRgb)
pub fn lab_rgb64(l: f64, a: f64, b: f64) -> [f64; 3] {
    let v = lab_lin64(l, a, b);
    let un = |v: f64| {
        (255.0
            * (if v <= 0.0031308 {
                12.92 * v
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            })
            .clamp(0.0, 1.0))
        .round()
    };
    [un(v[0]), un(v[1]), un(v[2])]
}

/// 웹 labFit: 화면에 나오는 색이 될 때까지 진하기만 줄여요.
pub fn lab_fit64(l: f64, c: f64, h: f64) -> [f64; 3] {
    let ok = |c: f64| {
        let v = lab_lin64(l, c * h.cos(), c * h.sin());
        let e = 1e-4;
        v.iter().all(|x| *x >= -e && *x <= 1.0 + e)
    };
    let mut c = c;
    if !ok(c) {
        let (mut lo, mut hi) = (0.0, c);
        for _ in 0..14 {
            let mid = (lo + hi) / 2.0;
            if ok(mid) {
                lo = mid
            } else {
                hi = mid
            }
        }
        c = lo;
    }
    lab_rgb64(l, c * h.cos(), c * h.sin())
}
