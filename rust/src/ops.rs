//! 그리기 계산: 붓 모양, 직선, 사각형, 원, 채우기, 마술봉.

use crate::color::Px;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pattern {
    Full,
    Checker,
    Dots25,
    Dense75,
    HLines,
    VLines,
}

impl Pattern {
    pub const ALL: [Pattern; 6] = [
        Pattern::Full,
        Pattern::Checker,
        Pattern::Dots25,
        Pattern::Dense75,
        Pattern::HLines,
        Pattern::VLines,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Pattern::Full => "꽉 채움",
            Pattern::Checker => "체크 50%",
            Pattern::Dots25 => "점 25%",
            Pattern::Dense75 => "촘촘 75%",
            Pattern::HLines => "가로줄",
            Pattern::VLines => "세로줄",
        }
    }
    /// 칸 자리에 고정된 무늬라 이어 칠해도 맞물려요.
    pub fn hit(self, x: i32, y: i32) -> bool {
        let (x, y) = (x.rem_euclid(2), y.rem_euclid(2));
        match self {
            Pattern::Full => true,
            Pattern::Checker => (x + y) % 2 == 0,
            Pattern::Dots25 => x == 0 && y == 0,
            Pattern::Dense75 => !(x == 1 && y == 1),
            Pattern::HLines => y == 0,
            Pattern::VLines => x == 0,
        }
    }
}

/// 붓 크기 size인 정사각형 붓의 칸들(가운데 기준)
pub fn stamp(cx: i32, cy: i32, size: i32, round: bool, out: &mut Vec<(i32, i32)>) {
    let r0 = (size - 1) / 2;
    let rr = (size as f32 / 2.0).powi(2);
    for dy in 0..size {
        for dx in 0..size {
            let (ox, oy) = (dx - r0, dy - r0);
            if round && size > 2 {
                let (fx, fy) = (dx as f32 + 0.5 - size as f32 / 2.0, dy as f32 + 0.5 - size as f32 / 2.0);
                if fx * fx + fy * fy > rr + 0.01 {
                    continue;
                }
            }
            out.push((cx + ox, cy + oy));
        }
    }
}

/// 두 칸 사이 직선(브레젠햄)
pub fn line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    loop {
        v.push((x, y));
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    v
}

/// 2:1 아이소메트릭 직선: 끈 방향에서 가장 가까운 가로·세로·2:1 대각선에 붙고, 대각선은 늘 가로 2칸에 세로 1칸씩 가요.
pub fn iso_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let (ax, ay) = (dx.abs() as f32, dy.abs() as f32);
    // 이웃한 두 방향의 가운데 각도에서 갈라요: tan(26.57°/2) ≈ 0.236, tan((26.57°+90°)/2) ≈ 1.618
    if ay <= ax * 0.236 {
        return line(x0, y0, x1, y0);
    }
    if ay >= ax * 1.618 {
        return line(x0, y0, x0, y1);
    }
    // 끝점을 (2,1) 방향에 내린 자리까지, 2칸짜리 계단 단위로
    let steps = ((2.0 * ax + ay) / 5.0) as i32 + 1;
    (0..steps * 2).map(|i| (x0 + i * dx.signum(), y0 + i / 2 * dy.signum())).collect()
}

pub fn rect(x0: i32, y0: i32, x1: i32, y1: i32, filled: bool) -> Vec<(i32, i32)> {
    let (ax, bx, ay, by) = (x0.min(x1), x0.max(x1), y0.min(y1), y0.max(y1));
    let mut v = Vec::new();
    for y in ay..=by {
        for x in ax..=bx {
            if filled || x == ax || x == bx || y == ay || y == by {
                v.push((x, y));
            }
        }
    }
    v
}

/// 두 꼭짓점 상자 안에 꼭 맞는 타원(테두리 또는 속 채움)
pub fn ellipse(x0: i32, y0: i32, x1: i32, y1: i32, filled: bool) -> Vec<(i32, i32)> {
    let (ax, bx, ay, by) = (x0.min(x1), x0.max(x1), y0.min(y1), y0.max(y1));
    let (cx, cy) = ((ax + bx) as f32 / 2.0, (ay + by) as f32 / 2.0);
    let (rx, ry) = ((bx - ax) as f32 / 2.0 + 0.5, (by - ay) as f32 / 2.0 + 0.5);
    let inside = |x: i32, y: i32| {
        let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
        dx * dx + dy * dy <= 1.0
    };
    let mut v = Vec::new();
    for y in ay..=by {
        for x in ax..=bx {
            if !inside(x, y) {
                continue;
            }
            if filled || !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1) {
                v.push((x, y));
            }
        }
    }
    v
}

fn close(a: Px, b: Px, tol: u8) -> bool {
    if a[3] == 0 && b[3] == 0 {
        return true;
    }
    (0..4).all(|k| (a[k] as i32 - b[k] as i32).unsigned_abs() <= tol as u32)
}

/// 같은 색 영역 지도. contiguous=false면 떨어진 같은 색도 골라요.
pub fn region(px: &[Px], w: usize, h: usize, sx: usize, sy: usize, tol: u8, contiguous: bool) -> Vec<bool> {
    let target = px[sy * w + sx];
    let mut m = vec![false; w * h];
    if !contiguous {
        for (i, p) in px.iter().enumerate() {
            m[i] = close(*p, target, tol);
        }
        return m;
    }
    let mut stack = vec![(sx, sy)];
    m[sy * w + sx] = true;
    while let Some((x, y)) = stack.pop() {
        let mut nb = |nx: usize, ny: usize| {
            let i = ny * w + nx;
            if !m[i] && close(px[i], target, tol) {
                m[i] = true;
                stack.push((nx, ny));
            }
        };
        if x > 0 {
            nb(x - 1, y)
        }
        if x + 1 < w {
            nb(x + 1, y)
        }
        if y > 0 {
            nb(x, y - 1)
        }
        if y + 1 < h {
            nb(x, y + 1)
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_endpoints() {
        let l = line(0, 0, 5, 2);
        assert_eq!(l.first(), Some(&(0, 0)));
        assert_eq!(l.last(), Some(&(5, 2)));
        assert_eq!(l.len(), 6);
    }
    #[test]
    fn iso_line_even_steps() {
        // 어디로 끌어도 가로·세로이거나, 모든 계단이 정확히 2칸
        for x in -40..=40 {
            for y in -40..=40 {
                let l = iso_line(0, 0, x, y);
                assert_eq!(l[0], (0, 0));
                if l.iter().all(|p| p.1 == 0) && y.abs() * 4 <= x.abs() || l.iter().all(|p| p.0 == 0) {
                    continue;
                }
                assert_eq!(l.len() % 2, 0);
                for (i, p) in l.iter().enumerate() {
                    let i = i as i32;
                    assert_eq!(*p, (i * x.signum(), i / 2 * y.signum()));
                }
                let e = l[l.len() - 1];
                // 가장 멀리 붙는 때가 31.7° 벗어난 때라, 끝점은 sin(31.7°) ≈ 0.53배 안에 있어요(계단 단위 2칸 더)
                let off = ((e.0 - x) as f32).hypot((e.1 - y) as f32);
                assert!(off <= 0.53 * (x as f32).hypot(y as f32) + 2.0);
            }
        }
        // 딱 맞는 끝점이면 그 자리에서 끝나요
        assert_eq!(iso_line(3, 5, 3 + 39, 5 - 19).last(), Some(&(42, -14)));
        assert_eq!(iso_line(0, 0, 0, 0), vec![(0, 0)]);
    }
    #[test]
    fn fill_region() {
        let mut px = vec![[0u8; 4]; 9];
        px[4] = [1, 1, 1, 255];
        let m = region(&px, 3, 3, 0, 0, 0, true);
        assert_eq!(m.iter().filter(|b| **b).count(), 8);
    }
    #[test]
    fn stamp_sizes() {
        let mut v = vec![];
        stamp(0, 0, 3, false, &mut v);
        assert_eq!(v.len(), 9);
        v.clear();
        stamp(0, 0, 1, true, &mut v);
        assert_eq!(v, vec![(0, 0)]);
    }
}
