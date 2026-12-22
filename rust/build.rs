//! Windows 실행 파일에 앱 아이콘을 넣어요. 도구가 없어서 못 넣어도 빌드는 계속해요.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "도트 공방");
        res.set("FileDescription", "도트 공방");
        if let Err(e) = res.compile() {
            println!("cargo:warning=아이콘을 넣지 못했어요: {e}");
        }
    }
}
