//! Claude 연동: 앱 쪽 통로(이 컴퓨터 안에서만 열리는 포트)와 Claude 데스크톱 등록.
//! Claude → `dot-gongbang --mcp`(mcp.rs) → 이 통로 → 화면 스레드(app/link_ui.rs) → draw.rs 순서로 명령이 가요.
//! 한 번 연결에 명령 하나: {"token","tool","args"} 한 줄을 받고 Answer 한 줄을 돌려줘요.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

/// Claude 데스크톱 설정에 적는 이름
pub const SERVER_NAME: &str = "dot-gongbang";
/// 명령 한 줄의 최대 길이
const MAX_LINE: u64 = 4 * 1024 * 1024;
/// 화면이 명령을 집어 갈 때까지 기다리는 시간
const WAIT: Duration = Duration::from_secs(10);

/// 켜진 앱을 찾는 파일(link.json)
#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct Endpoint {
    pub port: u16,
    pub token: String,
}

#[derive(Serialize, Deserialize)]
struct Call {
    token: String,
    tool: String,
    #[serde(default)]
    args: Value,
}

/// 명령 결과
#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Answer {
    pub ok: bool,
    pub text: String,
    /// PNG(base64)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub png: Option<String>,
}

impl Answer {
    pub fn err(s: impl Into<String>) -> Self {
        Self { ok: false, text: s.into(), png: None }
    }
}

const WAITING: u8 = 0;
const TAKEN: u8 = 1;
const GONE: u8 = 2;

/// 화면 스레드로 넘기는 명령
pub struct Request {
    pub tool: String,
    pub args: Value,
    state: Arc<AtomicU8>,
    reply: Sender<Answer>,
}

impl Request {
    /// 실행해도 되는지. 기다리다 포기한 명령이면 false(뒤늦게 그려지지 않게).
    pub fn take(&self) -> bool {
        self.state.compare_exchange(WAITING, TAKEN, Ordering::SeqCst, Ordering::SeqCst).is_ok()
    }
    pub fn answer(self, a: Answer) {
        let _ = self.reply.send(a);
    }
}

/// 열려 있는 통로. 버리면 닫혀요.
pub struct Server {
    pub rx: Receiver<Request>,
    file: PathBuf,
    ep: Endpoint,
    stop: Arc<AtomicBool>,
}

impl Server {
    /// `wake`: 명령이 오면 화면을 깨우는 함수
    pub fn start(file: PathBuf, wake: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| format!("연동 통로를 열지 못했어요: {e}"))?;
        let port = l.local_addr().map_err(|e| e.to_string())?.port();
        let mut b = [0u8; 16];
        getrandom::fill(&mut b).map_err(|e| format!("연동 열쇠를 만들지 못했어요: {e}"))?;
        let ep = Endpoint { port, token: b.iter().map(|x| format!("{x:02x}")).collect() };
        write_endpoint(&file, &ep).map_err(|e| format!("연동 파일을 쓰지 못했어요: {e}"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        let (st, token, wake) = (stop.clone(), ep.token.clone(), Arc::new(wake));
        std::thread::spawn(move || {
            for s in l.incoming() {
                if st.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(s) = s else { continue };
                let (tx, token, wake) = (tx.clone(), token.clone(), wake.clone());
                std::thread::spawn(move || {
                    let _ = serve(s, &token, &tx, &*wake);
                });
            }
        });
        Ok(Self { rx, file, ep, stop })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // 나중에 켠 다른 창이 바꿔 쓴 파일은 두어요
        if read_endpoint(&self.file).as_ref() == Some(&self.ep) {
            let _ = std::fs::remove_file(&self.file);
        }
        // 기다리던 accept 를 깨워 끝내요
        let _ = connect(self.ep.port);
    }
}

fn connect(port: u16) -> std::io::Result<TcpStream> {
    TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), Duration::from_millis(500))
}

fn write_endpoint(file: &Path, ep: &Endpoint) -> std::io::Result<()> {
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d)?;
    }
    // 열쇠가 든 파일이라 이 사용자만 읽게 해요(Windows 는 %APPDATA% 가 이미 그래요)
    let _ = std::fs::remove_file(file);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(file)?.write_all(&serde_json::to_vec(ep)?)
}

fn read_endpoint(file: &Path) -> Option<Endpoint> {
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

/// 다른 창이 이미 연동 중인지
pub fn someone_else(file: &Path) -> bool {
    read_endpoint(file).is_some_and(|e| connect(e.port).is_ok())
}

fn serve(s: TcpStream, token: &str, tx: &Sender<Request>, wake: &dyn Fn()) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut line = String::new();
    BufReader::new((&s).take(MAX_LINE)).read_line(&mut line)?;
    let a = match serde_json::from_str::<Call>(&line) {
        Ok(c) if c.token == token => ask(c, tx, wake),
        Ok(_) => Answer::err("연동 열쇠가 달라요"),
        Err(_) => Answer::err("명령을 읽지 못했어요(너무 길면 나눠서 보내세요)"),
    };
    let mut out = serde_json::to_vec(&a)?;
    out.push(b'\n');
    (&s).write_all(&out)
}

fn ask(c: Call, tx: &Sender<Request>, wake: &dyn Fn()) -> Answer {
    let state = Arc::new(AtomicU8::new(WAITING));
    let (reply, get) = channel();
    let off = || Answer::err("사용자가 Claude 연동을 껐어요");
    if tx.send(Request { tool: c.tool, args: c.args, state: state.clone(), reply }).is_err() {
        return off();
    }
    wake();
    match get.recv_timeout(WAIT) {
        Ok(a) => a,
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => off(),
        Err(_) => {
            if state.compare_exchange(WAITING, GONE, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
                return Answer::err("도트 공방이 바빠서 아무것도 하지 않았어요(그리는 중이거나 파일 창이 열려 있을 수 있어요). 잠시 뒤 다시 하세요");
            }
            // 이미 실행을 시작했으면 끝까지 기다려요
            get.recv_timeout(WAIT * 2).unwrap_or_else(|_| Answer::err("결과를 받지 못했어요. view_canvas 로 확인하세요"))
        }
    }
}

/// 연결 다리(`--mcp`)가 켜진 앱에 명령 하나를 보내요
pub fn call(file: &Path, tool: &str, args: &Value) -> Answer {
    const OFF: &str = "도트 공방에 연결하지 못했어요. 사용자에게 도트 공방을 켜고 위쪽 'Claude 연동'에서 연동을 켜 달라고 하세요";
    let Some(ep) = read_endpoint(file) else { return Answer::err(OFF) };
    let Ok(s) = connect(ep.port) else { return Answer::err(OFF) };
    let go = || -> std::io::Result<Answer> {
        s.set_read_timeout(Some(WAIT * 4))?;
        let mut line = serde_json::to_vec(&json!({"token": ep.token, "tool": tool, "args": args}))?;
        if line.len() as u64 >= MAX_LINE {
            return Ok(Answer::err("명령이 너무 길어요. 나눠서 보내세요"));
        }
        line.push(b'\n');
        (&s).write_all(&line)?;
        let mut got = String::new();
        BufReader::new(&s).read_line(&mut got)?;
        Ok(serde_json::from_str(&got)?)
    };
    go().unwrap_or_else(|e| Answer::err(format!("도트 공방과 연결이 끊겼어요: {e}")))
}

// ---------- Claude 데스크톱에 등록 ----------

/// Claude 가 실행할 파일. 앱 실행 파일을 그대로 등록하면 Claude 가 켜져 있는 동안 새로 빌드하거나 바꿀 수 없어서 복사본을 써요.
fn bridge_path(dir: &Path) -> PathBuf {
    dir.join(format!("dot-gongbang-mcp{}", std::env::consts::EXE_SUFFIX))
}

/// 복사본을 지금 앱과 같게 맞춰요. 실행 중인 복사본은 지울 수 없지만 이름은 바꿀 수 있어요.
fn put_bridge(exe: &Path, to: &Path) -> std::io::Result<()> {
    let new = std::fs::read(exe)?;
    if std::fs::read(to).is_ok_and(|o| o == new) {
        return Ok(());
    }
    let olds: Vec<PathBuf> = (0..8).map(|i| to.with_extension(format!("old{i}"))).collect();
    for o in &olds {
        let _ = std::fs::remove_file(o);
    }
    if to.exists() {
        if let Some(o) = olds.iter().find(|o| !o.exists()) {
            std::fs::rename(to, o)?;
        }
    }
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::copy(exe, to).map(|_| ())
}

/// 이미 등록했으면 복사본을 새 판으로 바꿔요(앱을 새로 받았을 때)
pub fn refresh_bridge(dir: &Path) {
    let to = bridge_path(dir);
    if to.exists() {
        if let Ok(exe) = std::env::current_exe() {
            let _ = put_bridge(&exe, &to);
        }
    }
}

/// Claude 데스크톱 설정 폴더들. Windows 스토어 방식 설치는 Packages 아래의 따로 된 폴더를 읽어요.
fn claude_dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let mut v = vec![];
    if cfg!(windows) {
        let plain = env("APPDATA").map(|a| a.join("Claude")).filter(|d| d.is_dir());
        if let Some(rd) = env("LOCALAPPDATA").and_then(|l| std::fs::read_dir(l.join("Packages")).ok()) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with("Claude_") {
                    let d = e.path().join("LocalCache").join("Roaming").join("Claude");
                    if d.is_dir() || plain.is_none() {
                        v.push(d);
                    }
                }
            }
        }
        v.extend(plain);
    } else if let Some(h) = env("HOME") {
        let d = if cfg!(target_os = "macos") { h.join("Library/Application Support/Claude") } else { h.join(".config/Claude") };
        v.extend(Some(d).filter(|d| d.is_dir()));
    }
    v
}

fn entry(dir: &Path, link: &Path) -> Value {
    json!({"command": bridge_path(dir), "args": ["--mcp", link]})
}

/// 설정 글에 우리 항목을 넣은 새 글. 읽을 수 없는 설정은 건드리지 않아요.
fn with_entry(text: &str, e: &Value) -> Result<String, String> {
    let text = text.trim_start_matches('\u{feff}').trim();
    let mut v: Value = if text.is_empty() { json!({}) } else { serde_json::from_str(text).map_err(|e| format!("Claude 설정 파일을 읽지 못해 그대로 두었어요: {e}"))? };
    let bad = || "Claude 설정 파일 모양이 달라 그대로 두었어요".to_string();
    let servers = v.as_object_mut().ok_or_else(bad)?.entry("mcpServers").or_insert_with(|| json!({}));
    servers.as_object_mut().ok_or_else(bad)?.insert(SERVER_NAME.into(), e.clone());
    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())
}

const CONFIG: &str = "claude_desktop_config.json";

/// Claude 데스크톱에 등록돼 있는지
pub fn registered(dir: &Path, link: &Path) -> bool {
    let e = entry(dir, link);
    let dirs = claude_dirs();
    !dirs.is_empty()
        && bridge_path(dir).exists()
        && dirs.iter().all(|d| {
            std::fs::read_to_string(d.join(CONFIG))
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(s.trim_start_matches('\u{feff}')).ok())
                .is_some_and(|v| v["mcpServers"][SERVER_NAME] == e)
        })
}

/// Claude 데스크톱 설정에 이 앱을 적어요. 원래 설정은 옆에 .bak 으로 남겨요.
pub fn register(dir: &Path, link: &Path) -> Result<(), String> {
    let dirs = claude_dirs();
    if dirs.is_empty() {
        return Err("Claude 데스크톱 앱을 찾지 못했어요. 설치하고 한 번 켠 다음 다시 누르세요".into());
    }
    let e = entry(dir, link);
    // 하나라도 못 읽으면 아무것도 바꾸지 않아요
    let mut todo = vec![];
    for d in dirs {
        let p = d.join(CONFIG);
        let old = match std::fs::read_to_string(&p) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("Claude 설정 파일을 읽지 못했어요: {e}")),
        };
        todo.push((with_entry(&old, &e)?, old, p));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    put_bridge(&exe, &bridge_path(dir)).map_err(|e| format!("연결용 파일을 만들지 못했어요: {e}"))?;
    for (new, old, p) in todo {
        let w = || -> std::io::Result<()> {
            std::fs::create_dir_all(p.parent().unwrap())?;
            // 다시 등록할 때는 처음 남긴 .bak 을 지켜요
            if !old.is_empty() && old.trim() != new {
                std::fs::write(p.with_extension("json.dot-gongbang.bak"), &old)?;
            }
            crate::prefs::write_safe(&p, new.as_bytes())
        };
        w().map_err(|e| format!("Claude 설정 파일을 쓰지 못했어요: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dot-gongbang-link-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn round_trip_wrong_token_and_off() {
        let d = dir("rt");
        let f = d.join("link.json");
        let s = Server::start(f.clone(), || {}).unwrap();
        assert!(someone_else(&f));
        let f2 = f.clone();
        let t = std::thread::spawn(move || call(&f2, "hi", &json!({"a": 1})));
        let r = s.rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(r.take());
        assert_eq!((r.tool.as_str(), &r.args), ("hi", &json!({"a": 1})));
        r.answer(Answer { ok: true, text: "yes".into(), png: None });
        let a = t.join().unwrap();
        assert!(a.ok && a.text == "yes");

        let bad = d.join("bad.json");
        write_endpoint(&bad, &Endpoint { port: s.ep.port, token: "x".into() }).unwrap();
        assert!(!call(&bad, "hi", &Value::Null).ok);
        assert!(s.rx.try_recv().is_err());

        drop(s);
        assert!(!f.exists());
        assert!(!call(&f, "hi", &Value::Null).ok);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn closing_keeps_the_newer_windows_file() {
        let d = dir("two");
        let f = d.join("link.json");
        let a = Server::start(f.clone(), || {}).unwrap();
        let b = Server::start(f.clone(), || {}).unwrap();
        drop(a);
        assert!(read_endpoint(&f) == Some(b.ep.clone()));
        drop(b);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn config_keeps_other_settings() {
        let e = json!({"command": "x"});
        let s = with_entry("\u{feff}{\"mcpServers\":{\"blender\":{\"command\":\"b\"}},\"preferences\":{\"a\":1}}", &e).unwrap();
        let v: Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["mcpServers"]["blender"]["command"], "b");
        assert_eq!(v["preferences"]["a"], 1);
        assert_eq!(v["mcpServers"][SERVER_NAME], e);
        assert!(with_entry("", &e).is_ok());
        assert!(with_entry("{oops", &e).is_err());
        assert!(with_entry("{\"mcpServers\":[]}", &e).is_err());
    }

    #[test]
    fn bridge_copy_is_replaced() {
        let d = dir("br");
        let (exe, to) = (d.join("app"), d.join("sub").join("mcp.exe"));
        std::fs::write(&exe, "1").unwrap();
        put_bridge(&exe, &to).unwrap();
        std::fs::write(&exe, "2").unwrap();
        put_bridge(&exe, &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"2");
        std::fs::remove_dir_all(d).unwrap();
    }
}
