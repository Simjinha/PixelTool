//! 도트 공방 — Rust + egui 데스크톱 도트 편집기
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod app;
mod color;
mod convert;
mod doc;
mod edit;
mod layers;
mod ops;
mod prefs;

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
    let open = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("도트 공방")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("도트 공방", options, Box::new(move |cc| Ok(Box::new(app::DotApp::new(cc, open)))))
}
