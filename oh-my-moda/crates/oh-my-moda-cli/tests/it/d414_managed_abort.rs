//! D-414：managed 設定檔損毀時中止啟動；鍵的型別錯誤不中止，取最嚴格的值。
//! 隔離 HOME、假金鑰、本機 stub；預設模型一律由沙盒 managed 檔提供。
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const SENTINEL: &str = "D414-SENTINEL";

/// 回固定文字的端點；只計 POST 次數。
fn stub() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let posts = Arc::new(AtomicUsize::new(0));
    let seen = posts.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let post = loop {
                let Ok(n @ 1..) = stream.read(&mut tmp) else { break false };
                buf.extend_from_slice(&tmp[..n]);
                let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
                let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
                let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok());
                if buf.len() >= end + 4 + len.unwrap_or(0) {
                    break buf.starts_with(b"POST ");
                }
            };
            let body = match post {
                true => {
                    seen.fetch_add(1, Ordering::SeqCst);
                    json!({"id": "m", "type": "message", "role": "assistant", "model": "stub", "stop_reason": "end_turn",
                        "content": [{"type": "text", "text": "OK"}], "usage": {"input_tokens": 1, "output_tokens": 1}})
                }
                false => json!({"data": [{"id": "m-default"}, {"id": "m1"}, {"id": "m-other"}]}),
            }
            .to_string();
            let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    (port, posts)
}

struct Sandbox {
    root: tempfile::TempDir,
    port: u16,
    posts: Arc<AtomicUsize>,
}

struct Ran {
    out: Output,
    posts: usize,
}

impl Ran {
    fn text(&self) -> String {
        format!("{}{}", String::from_utf8_lossy(&self.out.stdout), String::from_utf8_lossy(&self.out.stderr))
    }

    fn ok(&self) -> bool {
        self.out.status.success() && self.posts > 0
    }

    /// 啟動前就中止：非零、沒有模型請求、輸出不含檔案內容。
    fn assert_aborted(&self, case: &str) {
        assert!(!self.out.status.success(), "{case}: {}", self.text());
        assert_eq!(self.posts, 0, "{case}");
        assert!(!self.text().contains(SENTINEL), "{case}: {}", self.text());
    }
}

impl Sandbox {
    /// 使用者層的 prompt hook 與 `--mcp-config` 伺服器各留一個標記檔。
    fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d414-").tempdir().unwrap();
        for dir in ["home/.ommd", "proj", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let (port, posts) = stub();
        let sb = Self { root, port, posts };
        let hook = format!("touch '{}'", sb.path("hook-ran").display());
        let user = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": hook}]}]}});
        std::fs::write(sb.path("home/.ommd/settings.json"), user.to_string()).unwrap();
        let server = json!({"command": "sh", "args": ["-c", format!("touch '{}'", sb.path("mcp-ran").display())]});
        std::fs::write(sb.path("mcp.json"), json!({"mcpServers": {"s": server}}).to_string()).unwrap();
        sb
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(rel)
    }

    /// 寫入 managed 檔；預設模型是 `m-default`。
    fn managed(&self, mut value: Value) {
        value["env"] = json!({"OMMD_MODEL": "m-default"});
        std::fs::write(self.path("managed.json"), value.to_string()).unwrap();
    }

    fn run(&self, args: &[&str]) -> Ran {
        let before = self.posts.load(Ordering::SeqCst);
        let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
            .current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        Ran { out, posts: self.posts.load(Ordering::SeqCst) - before }
    }

    fn prompt(&self, extra: &[&str]) -> Ran {
        let mcp = self.path("mcp.json");
        let mut args = vec!["-p", "go", "--mcp-config", mcp.to_str().unwrap()];
        args.extend(extra);
        self.run(&args)
    }

    fn markers(&self) -> bool {
        self.path("hook-ran").exists() || self.path("mcp-ran").exists()
    }
}

#[test]
fn unparsable_files_abort_before_anything_runs() {
    let truncated = format!(r#"{{"{SENTINEL}":"#);
    let array = format!(r#"["{SENTINEL}"]"#);
    for content in [truncated.as_str(), array.as_str(), ""] {
        let sb = Sandbox::new();
        std::fs::write(sb.path("managed.json"), content).unwrap();
        for extra in [&[][..], &["--bare"], &["--safe-mode"]] {
            let ran = sb.prompt(extra);
            ran.assert_aborted(content);
            assert!(ran.text().contains("managed.json"), "{}", ran.text());
            assert!(!sb.markers(), "{content} {extra:?}");
        }
    }
}

#[test]
fn unreadable_paths_abort_and_normal_ones_start() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let sb = Sandbox::new();
    let path = sb.path("managed.json");
    std::fs::create_dir(&path).unwrap();
    sb.prompt(&[]).assert_aborted("目錄");
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, "{}").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0)).unwrap();
    if std::fs::read(&path).is_err() {
        sb.prompt(&[]).assert_aborted("000");
    }
    std::fs::remove_file(&path).unwrap();
    symlink(sb.path("real.json"), &path).unwrap();
    sb.prompt(&[]).assert_aborted("斷掉的連結");
    assert!(!sb.markers());
    std::fs::write(sb.path("real.json"), r#"{"env":{"OMMD_MODEL":"m-default"}}"#).unwrap();
    let ran = sb.prompt(&[]);
    assert!(ran.ok() && sb.path("hook-ran").exists(), "{}", ran.text());
}

#[test]
fn hook_keys_with_a_wrong_type_do_not_abort() {
    for (key, value, hook_runs) in [
        ("allowManagedHooksOnly", json!("yes"), false),
        ("allowManagedHooksOnly", json!(false), true),
        ("disableAllHooks", json!("true"), true),
        ("disableAllHooks", json!(true), false),
    ] {
        let sb = Sandbox::new();
        sb.managed(json!({key: value}));
        let ran = sb.prompt(&[]);
        assert!(ran.ok(), "{key}={value}: {}", ran.text());
        assert_eq!(sb.path("hook-ran").exists(), hook_runs, "{key}={value}: {}", ran.text());
    }
}

#[test]
fn denied_models_types() {
    for (value, model, allowed) in [
        (json!("m1"), "m1", false),
        (json!(["m2"]), "m1", true),
        (json!(null), "m1", true),
        (json!(5), "m1", false),
    ] {
        let sb = Sandbox::new();
        sb.managed(json!({"deniedModels": value}));
        let ran = sb.run(&["-p", "go", "--model", model]);
        assert_eq!(ran.ok(), allowed, "{value}: {}", ran.text());
        assert_eq!(ran.posts > 0, allowed, "{value}");
        // 中止原因是 managed 設定，不是端點清單。
        assert!(allowed || ran.text().contains("deniedModels"), "{value}: {}", ran.text());
    }
}

#[test]
fn an_empty_available_list_leaves_only_the_default() {
    for list in [json!([]), json!(null), json!("m-other"), json!(["default"])] {
        for enforce in [false, true] {
            let sb = Sandbox::new();
            sb.managed(json!({"availableModels": list, "enforceAvailableModels": enforce}));
            let ran = sb.run(&["-p", "go"]);
            assert!(ran.ok(), "{list} {enforce}: {}", ran.text());
            let ran = sb.run(&["-p", "go", "--model", "m-other"]);
            ran.assert_aborted(&format!("{list} {enforce}"));
            assert!(ran.text().contains("availableModels"), "{list} {enforce}: {}", ran.text());
        }
    }
    let sb = Sandbox::new();
    sb.managed(json!({}));
    let ran = sb.run(&["-p", "go", "--model", "m-other"]);
    assert!(ran.ok(), "{}", ran.text());
}

#[test]
fn doctor_and_version_still_run_and_bg_leaves_no_record() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("managed.json"), format!(r#"{{"{SENTINEL}":"#)).unwrap();
    assert!(sb.run(&["--version"]).out.status.success());
    let doctor = sb.run(&["doctor"]);
    assert!(doctor.out.status.success(), "{}", doctor.text());
    assert!(doctor.text().contains("managed.json") && !doctor.text().contains(SENTINEL), "{}", doctor.text());
    sb.run(&["--bg", "go"]).assert_aborted("--bg");
    sb.run(&["mcp", "add", "x", "--", "true"]).assert_aborted("mcp add");
    let records = std::fs::read_dir(sb.path("home/.moda/background-sessions")).map_or(0, Iterator::count);
    assert_eq!(records, 0);
}
