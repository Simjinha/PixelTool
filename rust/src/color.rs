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

/// 휴 시프트 명암 단계(웹 rampOf): 어두운 n개 + 기본색 + 밝은 n개(어두운 색부터). 어두우면 푸른빛(264°), 밝으면 노란빛(100°) 쪽으로 돌아요.
pub fn ramp_of(c: Px, p: &crate::prefs::HueShift) -> Vec<Px> {
    let [l0, a, b] = lab64([c[0] as f64, c[1] as f64, c[2] as f64]);
    let c0 = a.hypot(b);
    let h0 = b.atan2(a);
    let r = std::f64::consts::PI / 180.0;
    let grey = (c0 / 0.03).clamp(0.0, 1.0);
    let turn = |tg: f64, deg: f64| {
        let d = (tg - h0).sin().atan2((tg - h0).cos());
        let amt = deg * r * grey;
        if amt >= 0.0 {
            h0 + d.signum() * d.abs().min(amt)
        } else {
            h0 - d.signum() * std::f64::consts::PI.min(-amt)
        }
    };
    let n = p.n.clamp(2, 5);
    let mut ws = vec![];
    let mut w = 0.0;
    for t in 1..=n {
        w += p.dark_m.powi(t as i32 - 1);
        ws.push(w);
    }
    let px = |v: [f64; 3]| [v[0] as u8, v[1] as u8, v[2] as u8, 255];
    let mut out = vec![];
    for t in (1..=n).rev() {
        let w = ws[t - 1];
        out.push(px(lab_fit64(
            (l0 - p.dark_l / 100.0 * w).clamp(0.02, 1.0),
            (c0 * (1.0 + p.dark_s / 100.0 * w)).max(0.0),
            turn(264.0 * r, p.dark_h * w),
        )));
    }
    out.push([c[0], c[1], c[2], 255]);
    for t in 1..=n {
        let t = t as f64;
        out.push(px(lab_fit64(
            (l0 + p.light_l / 100.0 * t).clamp(0.0, 0.995),
            (c0 * (1.0 + p.light_s / 100.0 * t)).max(0.0),
            turn(100.0 * r, p.light_h * t),
        )));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ramp_of_shape() {
        let r = ramp_of([180, 90, 60, 255], &crate::prefs::HueShift::default());
        assert_eq!(r.len(), 7);
        assert_eq!(r[3], [180, 90, 60, 255]);
        for w in r.windows(2) {
            let l = |c: Px| lab64([c[0] as f64, c[1] as f64, c[2] as f64])[0];
            assert!(l(w[0]) <= l(w[1]) + 1e-3);
        }
    }
    #[test]
    fn lab_roundtrip() {
        for c in [[0, 0, 0, 255], [255, 255, 255, 255], [200, 30, 90, 255], [12, 180, 240, 255]] {
            let [l, a, b] = lab64([c[0] as f64, c[1] as f64, c[2] as f64]);
            let r = lab_rgb64(l, a, b);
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

#[cfg(test)]
mod parity {
    #[test]
    #[ignore]
    fn dump_ramps() {
        use crate::prefs::HueShift;
        let mut out: Vec<Vec<String>> = vec![];
        for c in [[180, 90, 60], [20, 20, 20], [240, 230, 200], [40, 120, 200], [128, 128, 128]] {
            out.push(
                super::ramp_of([c[0], c[1], c[2], 255], &HueShift::default())
                    .iter()
                    .map(|p| super::hex(*p))
                    .collect(),
            );
        }
        let hs = HueShift {
            n: 5,
            dark_h: 20.0,
            dark_s: -30.0,
            dark_l: 5.0,
            dark_m: 1.6,
            light_h: -10.0,
            light_s: 20.0,
            light_l: 20.0,
        };
        for c in [[180, 90, 60], [40, 120, 200]] {
            out.push(
                super::ramp_of([c[0], c[1], c[2], 255], &hs)
                    .iter()
                    .map(|p| super::hex(*p))
                    .collect(),
            );
        }
        println!("RAMPS{}", serde_json::to_string(&out).unwrap());
    }
}
