//! D-145 測試共用：各層設定檔，以及由 Bash 工具寫出的環境。
//!
//! 沙盒、記錄請求的 stub 與外洩掃描沿用 D-242；子行程一律 `env_clear()`，只比對假值。
#![allow(dead_code)]

#[path = "../d242_key_endpoint/support.rs"]
mod base;

#[allow(unused_imports)] // 每個測試檔只用到其中一部分
pub use base::{count, Output, Sandbox, Stub, CALL_BASH, LEGACY_WARNING, RUN};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub type Env = BTreeMap<String, String>;

/// 階段 A 生效的層，依優先序由高至低。
pub const LAYERS: [Layer; 4] = [Layer::Managed, Layer::Custom, Layer::Ommd, Layer::Claude];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Managed,
    /// `--settings`
    Custom,
    /// `~/.ommd/settings.json`
    Ommd,
    /// `~/.claude/settings.json`
    Claude,
    Project,
    Local,
}

impl Layer {
    pub fn file(self) -> &'static str {
        match self {
            Self::Managed => "managed.json",
            Self::Custom => "custom.json",
            Self::Ommd => "home/.ommd/settings.json",
            Self::Claude => "home/.claude/settings.json",
            Self::Project => "proj/.claude/settings.json",
            Self::Local => "proj/.claude/settings.local.json",
        }
    }
}

/// 端點為 stub、帶有假金鑰的沙盒。
pub fn sandbox() -> Sandbox {
    Sandbox::ommd_endpoint().with("OMMD_AUTH_TOKEN", "FAKE-D145-SHELL-TOKEN")
}

/// shell 沒有設定端點的沙盒。請求一律先到作為 HTTP 代理的 stub，由請求行判定主機；
/// 程式選錯端點時，也不會連到內建預設的 `127.0.0.1:4000`（開發機可能有真的服務）。
pub fn without_endpoint() -> Sandbox {
    let sb = Sandbox::new();
    let proxy = sb.stub.url();
    sb.with("HTTP_PROXY", &proxy)
}

/// 經過代理 stub 的請求各自的主機。
pub fn hosts(stub: &Stub) -> Vec<String> {
    let target = |r: String| r.lines().next()?.split(' ').nth(1)?.strip_prefix("http://")?.split('/').next().map(String::from);
    stub.requests().into_iter().map(|r| target(r).expect("請求沒有經過代理")).collect()
}

/// 寫入 `layer` 的 `env`（取代整個檔案）。
pub fn set(sb: &Sandbox, layer: Layer, env: Value) {
    sb.write(layer.file(), &json!({ "env": env }));
}

/// 有 `--settings` 檔時加上旗標。
fn settings_args(sb: &Sandbox) -> Vec<String> {
    let custom = sb.path(Layer::Custom.file());
    if custom.exists() { vec!["--settings".into(), custom.display().to_string()] } else { Vec::new() }
}

/// 執行 `ommd -p`，並寫出除錯記錄。
#[track_caller]
pub fn print(sb: &Sandbox, extra: &[&str], prompt: &str) -> Output {
    let settings = settings_args(sb);
    let mut args: Vec<&str> = settings.iter().map(String::as_str).collect();
    args.extend_from_slice(extra);
    let out = sb.print_with(&args, prompt);
    assert_eq!(out.code, Some(0), "stdout：{}\nstderr：{}", out.stdout, out.stderr);
    out
}

/// 模型以 Bash 工具執行 `env -0`；回傳 Bash 看到的環境與執行結果。
#[track_caller]
pub fn bash_env(sb: &Sandbox, extra: &[&str]) -> (Env, Output) {
    let file = sb.path("bash.env");
    let _ = std::fs::remove_file(&file);
    let args = [&["--permission-mode", "bypassPermissions"], extra].concat();
    let out = print(sb, &args, CALL_BASH);
    let env = read_env(&std::fs::read(&file).unwrap_or_else(|_| panic!("Bash 沒有執行：{}", out.stderr)));
    std::fs::remove_file(&file).unwrap(); // 不列入外洩掃描
    (env, out)
}

pub fn read_env(bytes: &[u8]) -> Env {
    let text = String::from_utf8_lossy(bytes);
    text.split('\0').filter_map(|e| e.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect()
}

/// Bash 內 `T_X` 的值。
#[track_caller]
pub fn t_x(sb: &Sandbox, extra: &[&str]) -> Option<String> {
    bash_env(sb, extra).0.remove("T_X")
}

/// 主對話請求的 `model`。
#[track_caller]
pub fn models(stub: &Stub) -> Vec<String> {
    let posts = stub.requests().into_iter().filter(|r| r.starts_with("POST"));
    posts
        .map(|r| {
            let body: Value = serde_json::from_str(r.split_once("\r\n\r\n").unwrap().1).unwrap();
            body["model"].as_str().unwrap().to_string()
        })
        .collect()
}

pub fn read_debug_log(sb: &Sandbox) -> String {
    std::fs::read_to_string(sb.path("debug.log")).unwrap()
}
