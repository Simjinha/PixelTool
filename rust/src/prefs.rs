//! 이 컴퓨터에 남는 설정(웹의 localStorage 'dot32:*' 대신): 휴 시프트, 내 팔레트, 단축키, 보기 설정, 붓 설정 등.
//! Windows: %APPDATA%\dot-gongbang\settings.json · 그 밖: ~/.config/dot-gongbang/settings.json

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// 휴 시프트(명암 단계) 설정. 웹 HS 와 같아요.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HueShift {
    pub n: usize,
    pub dark_h: f64,
    pub dark_s: f64,
    pub dark_l: f64,
    pub dark_m: f64,
    pub light_h: f64,
    pub light_s: f64,
    pub light_l: f64,
}

impl Default for HueShift {
    fn default() -> Self {
        Self {
            n: 3,
            dark_h: 8.0,
            dark_s: 6.0,
            dark_l: 11.0,
            dark_m: 1.0,
            light_h: 6.0,
            light_s: -10.0,
            light_l: 10.0,
        }
    }
}

/// 이름 붙은 팔레트
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NamedPal {
    pub name: String,
    pub colors: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub hs: HueShift,
    pub pals: Vec<NamedPal>,
    /// 도구 단축키 바꾼 것: 도구 이름 → 키 이름
    pub keys: Vec<(String, String)>,
    /// 굵은 격자 간격(0 = 없음)
    pub grid_step: usize,
    pub snap: bool,
    pub ref_opacity: u8,
    pub ref_under: bool,
    pub ref_on: bool,
    pub reduce_size: i32,
    pub reduce_tol: i32,
    pub smudge_size: i32,
    /// 벡터: 새 선 두께(0 = 채우기만), 칸 가운데에 맞추기, 채우기, 도형(0 직선·1 사각형·2 원), 이어진 선도 같이
    /// PNG 빠른 저장 폴더(작업 파일이 없을 때)
    pub qs_dir: String,
    /// 최근 작업 파일들
    pub recent: Vec<String>,
    /// 옛 판이 남긴 자동 저장본이 어느 작업 파일의 것인지(이제는 자동 저장본 안에 적어요)
    pub autosave_of: String,
    pub vec_w: u8,
    pub vec_snap: bool,
    pub vt_fill: bool,
    pub vt_shape: u8,
    pub vt_link: bool,
    pub smudge_str: i32,
    pub smudge_pal: bool,
    pub grad_shape: String,
    pub grad_steps: usize,
    pub grad_dither: bool,
    pub swap_tol: i32,
    /// 마술봉 '선은 선 전체'와 그 비슷한 정도(OKLab ×100)
    pub wand_line: bool,
    pub wand_ltol: i32,
    /// 직선: 2:1 아이소메트릭으로 붙이기
    pub line_iso: bool,
    pub swap_keep: bool,
    pub swap_all: bool,
    pub tone_str: i32,
    pub tone_mode: String,
    pub tone_pal: bool,
    /// 저장한 선택(캔버스 크기 "가로x세로"마다, 고른 칸 번호)
    pub sel_saved: std::collections::BTreeMap<String, Vec<Vec<u32>>>,
    /// 안내선(캔버스 크기마다): (세로줄인지, 칸 경계 위치)
    pub guides: std::collections::BTreeMap<String, Vec<(bool, usize)>>,
    /// 참고 이미지 파일
    pub ref_path: String,
    /// 창 안쪽 크기(점 단위)와 최대화 여부. 다음에 켤 때 그대로 써요.
    pub win_size: [f32; 2],
    pub win_max: bool,
    /// 마지막에 쓰던 작업 파일(켤 때 이어서 열어요. 새 그림이면 빈칸)
    pub last_file: String,
    /// Claude 연동을 켜 두었는지
    pub link_on: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            hs: HueShift::default(),
            pals: vec![],
            keys: vec![],
            grid_step: 8,
            snap: true,
            ref_opacity: 40,
            ref_under: false,
            ref_on: true,
            reduce_size: 3,
            qs_dir: String::new(),
            recent: vec![],
            autosave_of: String::new(),
            vec_w: 1,
            vec_snap: true,
            vt_fill: false,
            vt_shape: 1,
            vt_link: true,
            reduce_tol: 8,
            smudge_size: 3,
            smudge_str: 70,
            smudge_pal: true,
            grad_shape: "lin".into(),
            grad_steps: 4,
            grad_dither: true,
            swap_tol: 30,
            wand_line: true,
            wand_ltol: 30,
            line_iso: false,
            swap_keep: true,
            swap_all: false,
            tone_str: 2,
            tone_mode: "natural".into(),
            tone_pal: false,
            sel_saved: Default::default(),
            guides: Default::default(),
            ref_path: String::new(),
            win_size: [1280.0, 800.0],
            win_max: false,
            last_file: String::new(),
            link_on: false,
        }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("dot-gongbang").join("settings.json"))
}

/// 설정 폴더의 다른 파일
pub fn config_file(name: &str) -> Option<PathBuf> {
    path().map(|p| p.with_file_name(name))
}

/// 자동 저장 작업 파일
pub fn autosave_path() -> Option<PathBuf> {
    config_file("autosave.dotpj")
}

/// 옆에 다 쓴 다음 바꿔치기해요. 쓰다가 꺼져도 원래 파일은 그대로예요.
pub fn write_safe(path: &Path, data: &[u8]) -> std::io::Result<()> {
    // 바로 가기(심볼릭 링크)면 가리키는 파일을 바꿔요
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut tmp = real.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let r = std::fs::File::create(&tmp)
        .and_then(|mut f| {
            f.write_all(data)?;
            f.sync_all()
        })
        .and_then(|_| std::fs::rename(&tmp, &real));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// 자동 저장본이 작업 파일보다 새것인지. 작업 파일이 없으면 자동 저장본을 써요.
pub fn autosave_is_newer(auto: &Path, of: &str) -> bool {
    let t = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    match (t(auto), t(Path::new(of))) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(a), Some(f)) => of.is_empty() || a > f,
    }
}

impl Prefs {
    pub fn load() -> Self {
        path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(p) = path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = write_safe(&p, serde_json::to_string_pretty(self).unwrap_or_default().as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dot-gongbang-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn write_safe_replaces_and_leaves_no_tmp() {
        let d = dir("ws");
        let p = d.join("a v1.2.dotpj");
        write_safe(&p, b"one").unwrap();
        write_safe(&p, b"two").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"two");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn stale_autosave_loses_to_saved_file() {
        let d = dir("as");
        let (a, f) = (d.join("autosave.dotpj"), d.join("w.dotpj"));
        assert!(!autosave_is_newer(&a, ""));
        std::fs::write(&a, "a").unwrap();
        assert!(autosave_is_newer(&a, ""));
        assert!(autosave_is_newer(&a, &f.to_string_lossy()));
        std::fs::write(&f, "f").unwrap();
        let set = |p: &Path, s| std::fs::File::options().write(true).open(p).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(s)).unwrap();
        set(&a, 100);
        set(&f, 200);
        assert!(!autosave_is_newer(&a, &f.to_string_lossy()));
        set(&a, 300);
        assert!(autosave_is_newer(&a, &f.to_string_lossy()));
        std::fs::remove_dir_all(d).unwrap();
    }
}
