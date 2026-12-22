//! 도트 공방 — Rust + egui 데스크톱 도트 편집기
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod anim;
mod animio;
mod app;
mod color;
mod convert;
mod doc;
mod draw;
mod edit;
mod layers;
mod link;
mod mcp;
mod ops;
mod prefs;
mod space;
mod vector;

fn main() -> eframe::Result {
    // 창 없이 변환만: dot-gongbang --convert 원본.png 가로 세로 결과.png [설정.json]
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("--convert") && args.len() >= 6 {
        let src = doc::load_src(std::path::Path::new(&args[2])).expect("원본");
        let (w, h): (usize, usize) = (args[3].parse().unwrap(), args[4].parse().unwrap());
        let s: convert::ConvSettings = args
            .get(6)
            .map(|p| serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap())
            .unwrap_or_default();
        let (out, info) = convert::convert(&s, &src, w, h);
        let mut raw: Vec<u8> = out.iter().flatten().copied().collect();
        if w == h {
            for (i, c) in convert::outline_cells(&s, &raw.clone(), w) {
                raw[i * 4..i * 4 + 4].copy_from_slice(&c);
            }
        }
        image::save_buffer(&args[5], &raw, w as u32, h as u32, image::ExtendedColorType::Rgba8).unwrap();
        println!("{info:?}");
        return Ok(());
    }
    // Claude 데스크톱이 실행하는 연결 다리: dot-gongbang --mcp link.json
    if args.get(1).map(|s| s.as_str()) == Some("--mcp") {
        let link = args.get(2).map(std::path::PathBuf::from).or_else(|| prefs::config_file("link.json"));
        mcp::run(&link.expect("link.json"));
        return Ok(());
    }
    // 웹과 비교용: dot-gongbang --anim 그림.png '장 JSON' 결과.rgba
    if args.get(1).map(|s| s.as_str()) == Some("--anim") && args.len() >= 5 {
        let (w, h, px) = doc::load_image(std::path::Path::new(&args[2])).expect("그림");
        let fr: anim::Frame = serde_json::from_str(&args[3]).expect("장");
        let r = anim::ensure_rig(&px, w, h, None);
        let a = anim::def_anims().remove(0);
        let c = anim::composite(&r, &a, &fr, true);
        let raw: Vec<u8> = c.px.iter().flatten().copied().collect();
        std::fs::write(&args[4], raw).unwrap();
        println!(
            "{} {} neck={} hip={} armL={} armR={} split={}",
            c.vw, c.vh, r.rig.neck, r.rig.hip, r.rig.arm_l, r.rig.arm_r, r.rig.split
        );
        return Ok(());
    }
    // 웹과 비교용: --vec raster N '레이어 JSON' out.rgba / --vec trace N 그림.rgba 0|1 out.rgba
    if args.get(1).map(|s| s.as_str()) == Some("--vec") && args.len() >= 5 {
        let n: usize = args[3].parse().expect("N");
        let mut o = vec![0u8; n * n * 4];
        let put = |o: &mut Vec<u8>, d: std::collections::BTreeMap<usize, color::Px>| {
            for (i, c) in d {
                o[i * 4..i * 4 + 4].copy_from_slice(&c);
            }
        };
        if args[2] == "raster" {
            let v: vector::VecData = serde_json::from_str(&args[4]).expect("레이어");
            put(&mut o, vector::raster(&v, None, n, n));
            std::fs::write(&args[5], o).unwrap();
        } else {
            let raw = std::fs::read(&args[4]).unwrap();
            let px: Vec<color::Px> = raw.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
            let ps = vector::trace(&px, None, n, n, args[5] == "1");
            println!("{}", ps.len());
            put(&mut o, vector::raster_paths(&ps, &vector::Mat::ident(), n, n));
            std::fs::write(&args[6], o).unwrap();
        }
        return Ok(());
    }
    let open = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("도트 공방")
            .with_icon(icon())
            .with_inner_size(prefs::Prefs::load().win_size)
            .with_min_inner_size([720.0, 480.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("도트 공방", options, Box::new(move |cc| Ok(Box::new(app::DotApp::new(cc, open)))))
}

/// 창·작업 표시줄 아이콘(웹 판과 같은 그림)
fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("assets/icon.png")
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_is_a_picture() {
        let i = super::icon();
        assert_eq!((i.width, i.height), (192, 192));
        assert!(i.rgba.chunks(4).any(|p| p[3] > 0));
    }
}
