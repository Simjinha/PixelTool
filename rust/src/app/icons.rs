//! 아이콘: 글꼴 문자 대신 24칸 격자에 굵은 선·채운 면으로 직접 그려요.
//! 글꼴에 따라 크기·굵기가 들쭉날쭉하지 않고, 화면 배율이 커져도 또렷해요.

use egui::{Atom, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Hand,
    Pencil,
    Eraser,
    Fill,
    Line,
    Rect,
    Ellipse,
    Picker,
    Select,
    Lasso,
    Wand,
    Shade,
    /// 색 바꾸기 도구(칠한 칸 → 다른 칸)
    Recolor,
    Reduce,
    Smudge,
    Grad,
    VPen,
    VBrush,
    VSel,
    VShape,
    Pose,
    Move,
    Slice,
    Tile,
    /// 주색·보조색 맞바꾸기
    Swap,
    Undo,
    Redo,
    Plus,
    Copy,
    Up,
    Down,
    MergeDown,
    Trash,
    Eye,
    EyeOff,
    Lock,
    Folder,
    Fx,
    Close,
    Play,
    Pause,
    Prev,
    Next,
}

/// 글자 옆·작은 버튼에 넣는 크기
pub const SMALL: f32 = 16.0;

/// 버튼·라벨에 넣는 아이콘 조각. `ui.button(ic(Icon::Plus))`, `(ic(Icon::Play), "재생")`처럼 써요.
pub fn ic(icon: Icon) -> Atom<'static> {
    Atom::paint(Vec2::splat(SMALL), move |ui, args| {
        paint(ui.painter(), args.rect, icon, ui.visuals().strong_text_color());
    })
}

/// 버튼이 아닌 표시용 아이콘
pub fn show(ui: &mut Ui, icon: Icon) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(SMALL), Sense::hover());
    paint(ui.painter(), r, icon, ui.visuals().strong_text_color());
    resp
}

/// 왼쪽 도구 상자의 큰 아이콘 버튼
pub fn tool_button(ui: &mut Ui, icon: Icon, name: &str, selected: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(38.0, 34.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, name));
    let v = ui.style().interact_selectable(&resp, selected);
    ui.painter().rect(r, v.corner_radius, v.weak_bg_fill, v.bg_stroke, StrokeKind::Inside);
    let c = if selected { Color32::WHITE } else { ui.visuals().strong_text_color().gamma_multiply(0.92) };
    paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(24.0)), icon, c);
    resp
}

/// `r`(정사각형)에 맞춰 그려요.
pub fn paint(p: &Painter, r: Rect, icon: Icon, col: Color32) {
    p.extend(shapes(r, icon, col));
}

/// 24칸 좌표를 화면 좌표로 옮겨 모양을 모아요.
struct Pad {
    o: Pos2,
    k: f32,
    col: Color32,
    out: Vec<Shape>,
}

type P = (f32, f32);

impl Pad {
    fn at(&self, (x, y): P) -> Pos2 {
        self.o + Vec2::new(x, y) * self.k
    }
    fn pts(&self, v: &[P]) -> Vec<Pos2> {
        v.iter().map(|&q| self.at(q)).collect()
    }
    /// 작게 그려도 선이 흐려지지 않게 1.4보다 가늘어지지 않아요
    fn stroke(&self, w: f32) -> Stroke {
        Stroke::new((w * self.k).max(1.4), self.col)
    }
    fn line(&mut self, w: f32, v: &[P]) {
        self.out.push(Shape::line(self.pts(v), self.stroke(w)));
    }
    fn closed(&mut self, w: f32, v: &[P]) {
        self.out.push(Shape::closed_line(self.pts(v), self.stroke(w)));
    }
    /// 끝이 둥근 굵은 막대
    fn bar(&mut self, w: f32, a: P, b: P) {
        self.line(w, &[a, b]);
        self.dot(a, w / 2.0);
        self.dot(b, w / 2.0);
    }
    /// 채운 볼록 다각형(시계 방향)
    fn poly(&mut self, v: &[P]) {
        self.out.push(Shape::convex_polygon(self.pts(v), self.col, Stroke::NONE));
    }
    fn dot(&mut self, c: P, r: f32) {
        self.out.push(Shape::circle_filled(self.at(c), r * self.k, self.col));
    }
    fn ring(&mut self, w: f32, c: P, r: f32) {
        self.out.push(Shape::circle_stroke(self.at(c), r * self.k, self.stroke(w)));
    }
    fn block(&mut self, a: P, b: P) {
        self.out.push(Shape::rect_filled(Rect::from_min_max(self.at(a), self.at(b)), 0.0, self.col));
    }
    fn frame(&mut self, w: f32, a: P, b: P, round: f32) {
        let r = Rect::from_min_max(self.at(a), self.at(b));
        self.out.push(Shape::rect_stroke(r, round * self.k, self.stroke(w), StrokeKind::Middle));
    }
    /// 3차 베지어
    fn curve(&mut self, w: f32, a: P, b: P, c: P, d: P) {
        let v: Vec<P> = (0..=20)
            .map(|i| {
                let t = i as f32 / 20.0;
                let u = 1.0 - t;
                let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1))
            })
            .collect();
        self.line(w, &v);
    }
    /// 네 갈래 반짝이
    fn spark(&mut self, (x, y): P, r: f32) {
        let q = r * 0.27;
        self.poly(&[(x, y - r), (x + q, y), (x, y + r), (x - q, y)]);
        self.poly(&[(x - r, y), (x, y - q), (x + r, y), (x, y + q)]);
    }
    /// 되돌리기 화살표(`m`이면 좌우로 뒤집어 다시 실행)
    fn turn(&mut self, m: bool) {
        let f = |(x, y): P| if m { (24.0 - x, y) } else { (x, y) };
        self.line(2.4, &[f((5.0, 9.0)), f((14.0, 9.0))]);
        self.curve(2.4, f((14.0, 9.0)), f((21.5, 9.0)), f((21.5, 19.5)), f((14.0, 19.5)));
        self.line(2.4, &[f((14.0, 19.5)), f((8.0, 19.5))]);
        self.poly(&[f((2.0, 9.0)), f((9.0, 3.5)), f((9.0, 14.5))]);
    }
    /// 장 넘기기(`m`이면 앞 장)
    fn step(&mut self, m: bool) {
        let f = |(x, y): P| if m { (24.0 - x, y) } else { (x, y) };
        self.poly(&[f((5.0, 4.5)), f((15.0, 12.0)), f((5.0, 19.5))]);
        self.line(3.0, &[f((18.0, 4.5)), f((18.0, 19.5))]);
    }
}

fn shapes(r: Rect, icon: Icon, col: Color32) -> Vec<Shape> {
    let mut g = Pad { o: r.min, k: r.width() / 24.0, col, out: vec![] };
    match icon {
        Icon::Hand => {
            for (x, y) in [(8.0, 5.8), (11.4, 3.6), (14.8, 4.4), (18.2, 7.2)] {
                g.bar(2.5, (x, y), (x, 14.0));
            }
            g.bar(2.7, (3.6, 12.6), (8.4, 18.4));
            g.poly(&[(6.75, 12.5), (19.45, 12.5), (19.45, 16.5), (17.0, 21.8), (10.0, 21.8), (6.75, 17.5)]);
        }
        Icon::Pencil => {
            g.poly(&[(14.2, 5.4), (18.6, 9.8), (9.0, 19.4), (4.6, 15.0)]);
            g.poly(&[(15.6, 4.0), (17.4, 2.2), (21.8, 6.6), (20.0, 8.4)]);
            g.poly(&[(3.8, 16.4), (7.6, 20.2), (2.2, 21.8)]);
        }
        Icon::Eraser => {
            g.closed(2.0, &[(14.0, 3.5), (21.0, 10.5), (12.0, 19.5), (8.5, 19.5), (3.5, 14.5), (3.5, 14.0)]);
            g.poly(&[(14.0, 3.5), (21.0, 10.5), (15.2, 16.3), (8.2, 9.3)]);
            g.line(2.0, &[(9.0, 20.5), (21.5, 20.5)]);
        }
        Icon::Fill => {
            g.closed(2.0, &[(10.0, 4.5), (18.0, 12.5), (10.0, 20.5), (2.0, 12.5)]);
            g.poly(&[(2.0, 12.0), (18.0, 12.0), (18.0, 12.5), (10.0, 20.5), (2.0, 12.5)]);
            g.line(2.0, &[(6.5, 1.5), (12.0, 7.0)]);
            g.poly(&[(20.8, 13.5), (22.9, 18.2), (18.7, 18.2)]);
            g.dot((20.8, 18.8), 2.2);
        }
        Icon::Line => {
            g.line(2.4, &[(5.0, 19.0), (19.0, 5.0)]);
            g.block((2.5, 16.5), (7.5, 21.5));
            g.block((16.5, 2.5), (21.5, 7.5));
        }
        Icon::Rect => g.frame(2.4, (3.0, 5.0), (21.0, 19.0), 0.0),
        Icon::Ellipse => g.ring(2.4, (12.0, 12.0), 9.0),
        Icon::Picker => {
            g.bar(5.6, (16.4, 7.6), (18.6, 5.4));
            g.bar(2.8, (11.4, 6.6), (17.4, 12.6));
            g.closed(2.0, &[(12.4, 9.0), (15.0, 11.6), (7.4, 19.2), (3.6, 20.4), (4.8, 16.6)]);
        }
        Icon::Select => {
            for (sx, sy) in [(false, false), (true, false), (true, true), (false, true)] {
                let f = |(x, y): P| (if sx { 24.0 - x } else { x }, if sy { 24.0 - y } else { y });
                g.line(2.4, &[f((3.5, 8.0)), f((3.5, 3.5)), f((8.0, 3.5))]);
            }
            for v in [[(10.3, 3.5), (13.7, 3.5)], [(10.3, 20.5), (13.7, 20.5)], [(3.5, 10.3), (3.5, 13.7)], [(20.5, 10.3), (20.5, 13.7)]] {
                g.line(2.4, &v);
            }
        }
        Icon::Lasso => {
            let s = g.stroke(2.4);
            g.out.push(Shape::ellipse_stroke(g.at((12.5, 8.8)), Vec2::new(9.0, 6.0) * g.k, s));
            g.dot((6.6, 14.4), 2.6);
            g.curve(2.4, (6.6, 14.4), (3.0, 19.0), (9.0, 17.5), (9.0, 22.5));
        }
        Icon::Wand => {
            g.bar(3.2, (4.0, 20.0), (11.4, 12.6));
            g.spark((15.8, 8.2), 7.2);
            g.spark((5.8, 6.0), 3.6);
            g.spark((19.4, 18.4), 3.6);
        }
        Icon::Shade => {
            g.ring(2.2, (12.0, 12.0), 9.0);
            let half: Vec<P> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 16.0 - 0.5);
                    (12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin())
                })
                .collect();
            g.poly(&half);
        }
        Icon::Recolor => {
            g.block((2.0, 2.0), (11.0, 11.0));
            g.frame(2.2, (13.6, 13.6), (21.4, 21.4), 0.0);
            g.line(2.2, &[(13.4, 5.5), (18.0, 5.5), (18.0, 8.0)]);
            g.poly(&[(14.4, 7.6), (21.6, 7.6), (18.0, 11.8)]);
        }
        Icon::Reduce => {
            for y in [2.5, 9.8, 17.1] {
                g.block((2.0, y), (6.4, y + 4.4));
            }
            g.line(2.2, &[(8.4, 12.0), (10.6, 12.0)]);
            g.poly(&[(10.2, 8.4), (13.8, 12.0), (10.2, 15.6)]);
            g.block((15.0, 7.8), (23.0, 16.2));
        }
        Icon::Smudge => {
            // 손가락 끝과 밀린 자국
            g.line(2.0, &[(9.0, 1.5), (9.0, 10.5)]);
            g.line(2.0, &[(16.0, 1.5), (16.0, 10.5)]);
            g.curve(2.0, (9.0, 10.5), (9.0, 15.4), (16.0, 15.4), (16.0, 10.5));
            g.block((11.2, 7.6), (13.8, 11.6));
            g.curve(2.8, (2.0, 19.5), (7.0, 14.5), (8.5, 24.0), (13.0, 19.5));
            g.curve(2.8, (13.0, 19.5), (16.0, 16.5), (18.0, 22.0), (22.0, 18.0));
        }
        Icon::Grad => {
            g.frame(2.0, (2.5, 4.5), (21.5, 19.5), 0.0);
            g.block((2.5, 4.5), (9.0, 19.5));
            // 오른쪽으로 갈수록 성긴 디더링
            for (x, rows) in [(9.0, &[0, 2, 4][..]), (12.0, &[1, 3]), (15.0, &[2])] {
                for &j in rows {
                    let y = 4.5 + 3.0 * j as f32;
                    g.block((x, y), (x + 3.0, y + 3.0));
                }
            }
        }
        Icon::VPen => {
            g.block((7.5, 1.5), (16.5, 5.0));
            g.closed(2.0, &[(8.5, 7.0), (15.5, 7.0), (18.5, 13.0), (12.0, 22.0), (5.5, 13.0)]);
            g.dot((12.0, 12.4), 2.0);
            g.line(2.0, &[(12.0, 12.4), (12.0, 21.0)]);
        }
        Icon::VBrush => {
            g.curve(2.6, (4.5, 18.5), (8.0, 2.0), (16.0, 22.0), (19.5, 5.5));
            g.dot((4.5, 18.5), 3.0);
            g.dot((19.5, 5.5), 3.0);
        }
        Icon::VSel => {
            g.poly(&[(5.0, 2.0), (10.4, 14.4), (5.0, 19.4)]);
            g.poly(&[(5.0, 2.0), (18.0, 14.2), (10.4, 14.4)]);
            g.line(3.2, &[(9.2, 10.4), (13.6, 21.4)]);
            g.line(1.6, &[(6.4, 5.0), (10.4, 14.4)]);
        }
        Icon::VShape => {
            g.line(2.2, &[(8.6, 14.5), (3.0, 14.5), (3.0, 3.0), (14.5, 3.0), (14.5, 8.0)]);
            g.dot((15.8, 15.8), 6.0);
        }
        Icon::Pose => {
            g.dot((12.0, 4.4), 3.0);
            g.line(2.4, &[(4.5, 8.0), (12.0, 10.0), (19.5, 6.6)]);
            g.line(2.4, &[(12.0, 9.5), (12.0, 15.0)]);
            g.line(2.4, &[(6.5, 21.5), (12.0, 14.5), (17.5, 21.5)]);
            for q in [(4.5, 8.0), (19.5, 6.6), (6.5, 21.0), (17.5, 21.0)] {
                g.dot(q, 1.9);
            }
        }
        Icon::Move => {
            g.line(2.2, &[(12.0, 5.0), (12.0, 19.0)]);
            g.line(2.2, &[(5.0, 12.0), (19.0, 12.0)]);
            g.poly(&[(12.0, 1.5), (15.8, 6.4), (8.2, 6.4)]);
            g.poly(&[(12.0, 22.5), (8.2, 17.6), (15.8, 17.6)]);
            g.poly(&[(1.5, 12.0), (6.4, 8.2), (6.4, 15.8)]);
            g.poly(&[(22.5, 12.0), (17.6, 15.8), (17.6, 8.2)]);
        }
        Icon::Slice => {
            g.line(2.4, &[(6.5, 1.5), (6.5, 17.5), (22.5, 17.5)]);
            g.line(2.4, &[(1.5, 6.5), (17.5, 6.5), (17.5, 22.5)]);
        }
        Icon::Tile => {
            g.block((2.0, 2.0), (11.0, 11.0));
            g.block((13.0, 13.0), (22.0, 22.0));
            g.frame(2.0, (14.0, 3.0), (21.0, 10.0), 0.0);
            g.frame(2.0, (3.0, 14.0), (10.0, 21.0), 0.0);
        }
        Icon::Swap => {
            g.line(2.4, &[(2.5, 7.5), (16.0, 7.5)]);
            g.poly(&[(15.0, 2.5), (22.0, 7.5), (15.0, 12.5)]);
            g.line(2.4, &[(21.5, 16.5), (8.0, 16.5)]);
            g.poly(&[(9.0, 21.5), (2.0, 16.5), (9.0, 11.5)]);
        }
        Icon::Undo => g.turn(false),
        Icon::Redo => g.turn(true),
        Icon::Plus => {
            g.line(2.8, &[(12.0, 4.0), (12.0, 20.0)]);
            g.line(2.8, &[(4.0, 12.0), (20.0, 12.0)]);
        }
        Icon::Copy => {
            g.line(2.2, &[(6.0, 15.5), (3.0, 15.5), (3.0, 3.0), (15.5, 3.0), (15.5, 6.0)]);
            g.frame(2.2, (8.5, 8.5), (21.0, 21.0), 0.0);
        }
        Icon::Up => {
            g.line(2.8, &[(12.0, 21.0), (12.0, 9.0)]);
            g.poly(&[(12.0, 2.5), (19.5, 11.5), (4.5, 11.5)]);
        }
        Icon::Down => {
            g.line(2.8, &[(12.0, 3.0), (12.0, 15.0)]);
            g.poly(&[(12.0, 21.5), (4.5, 12.5), (19.5, 12.5)]);
        }
        Icon::MergeDown => {
            g.line(2.8, &[(12.0, 2.0), (12.0, 10.0)]);
            g.poly(&[(12.0, 16.5), (5.0, 8.5), (19.0, 8.5)]);
            g.line(3.0, &[(3.0, 20.5), (21.0, 20.5)]);
        }
        Icon::Trash => {
            g.line(2.4, &[(3.0, 6.0), (21.0, 6.0)]);
            g.line(2.4, &[(9.0, 5.0), (9.0, 2.5), (15.0, 2.5), (15.0, 5.0)]);
            g.closed(2.2, &[(5.5, 6.0), (18.5, 6.0), (17.3, 21.0), (6.7, 21.0)]);
            g.line(2.0, &[(10.0, 10.0), (10.0, 17.5)]);
            g.line(2.0, &[(14.0, 10.0), (14.0, 17.5)]);
        }
        Icon::Eye | Icon::EyeOff => {
            g.curve(2.2, (1.5, 12.0), (7.0, 3.0), (17.0, 3.0), (22.5, 12.0));
            g.curve(2.2, (1.5, 12.0), (7.0, 21.0), (17.0, 21.0), (22.5, 12.0));
            if icon == Icon::Eye {
                g.dot((12.0, 12.0), 4.0);
            } else {
                g.line(2.4, &[(4.0, 21.0), (20.0, 3.0)]);
            }
        }
        Icon::Lock => {
            g.block((4.0, 11.0), (20.0, 21.5));
            g.line(2.4, &[(7.5, 11.0), (7.5, 7.5)]);
            g.line(2.4, &[(16.5, 11.0), (16.5, 7.5)]);
            g.curve(2.4, (7.5, 7.5), (7.5, 1.5), (16.5, 1.5), (16.5, 7.5));
        }
        Icon::Folder => {
            g.block((2.0, 4.0), (10.5, 8.0));
            g.block((2.0, 7.0), (22.0, 20.0));
        }
        Icon::Fx => {
            g.spark((10.0, 13.0), 9.0);
            g.spark((19.0, 5.0), 4.5);
        }
        Icon::Close => {
            g.line(2.8, &[(5.0, 5.0), (19.0, 19.0)]);
            g.line(2.8, &[(19.0, 5.0), (5.0, 19.0)]);
        }
        Icon::Play => g.poly(&[(6.0, 3.5), (20.0, 12.0), (6.0, 20.5)]),
        Icon::Pause => {
            g.block((5.0, 4.0), (10.0, 20.0));
            g.block((14.0, 4.0), (19.0, 20.0));
        }
        Icon::Prev => g.step(true),
        Icon::Next => g.step(false),
    }
    g.out
}
