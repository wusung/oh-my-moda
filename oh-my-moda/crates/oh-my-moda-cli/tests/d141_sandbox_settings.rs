//! D-141／D-142：sandbox 設定由設定檔載入，經 `ommd -p` 呼叫 Bash 工具時真的生效。
//!
//! 127.0.0.1 stub 要求一次 `bash` 工具呼叫，並記下送回的 tool_result。HOME、cwd、TMPDIR、managed
//! 設定都在 tempdir；PATH 只有必要工具。`bwrap`、`socat` 是替身：啟動時的試跑成功，實際命令一律失敗，
//! 所以命令有沒有執行就代表它在沙箱外還是沙箱內。
#![cfg(unix)]

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

const USER: &str = "home/.ommd/settings.json";
const USER_LOW: &str = "home/.claude/settings.json";
const PROJECT: &str = "proj/.claude/settings.json";
const MANAGED: &str = "managed.json";
const SECRET: &str = "SECRET-MARK";
const DEPRECATED: &str = "舊寫法";

fn read_body(stream: &TcpStream) -> (String, String) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let mut reader = BufReader::new(stream);
    let (mut first, mut len) = (String::new(), 0usize);
    let _ = reader.read_line(&mut first);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    (first, String::from_utf8_lossy(&body).to_string())
}

fn sse(block: &Value, stop: &str) -> String {
    let (start, delta) = if block["type"] == "text" {
        (json!({"type":"text","text":""}), json!({"type":"text_delta","text":block["text"]}))
    } else {
        (
            json!({"type":"tool_use","id":block["id"],"name":block["name"],"input":{}}),
            json!({"type":"input_json_delta","partial_json":block["input"].to_string()}),
        )
    };
    [
        json!({"type":"message_start","message":{"id":"m","type":"message","role":"assistant","model":"mock","content":[],"stop_reason":null,"usage":{"input_tokens":1,"output_tokens":1}}}),
        json!({"type":"content_block_start","index":0,"content_block":start}),
        json!({"type":"content_block_delta","index":0,"delta":delta}),
        json!({"type":"content_block_stop","index":0}),
        json!({"type":"message_delta","delta":{"stop_reason":stop,"stop_sequence":null},"usage":{"output_tokens":1}}),
        json!({"type":"message_stop"}),
    ]
    .iter()
    .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
    .collect()
}

/// 請求中的 tool_result 內容；沒有則 `None`。
fn tool_result(body: &str) -> Option<String> {
    let body: Value = serde_json::from_str(body).ok()?;
    let block = body["messages"]
        .as_array()?
        .iter()
        .filter_map(|m| m["content"].as_array())
        .flatten()
        .find(|b| b["type"] == "tool_result")?;
    Some(block["content"].to_string())
}

/// 沒有 tool_result 的請求回 `bash` 呼叫，其餘記下結果並回文字 `done`。
fn start_stub(command: &str) -> (u16, Arc<Mutex<Option<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let call = json!({"type":"tool_use","id":"toolu_d141","name":"bash","input":{"command":command}});
    let seen = Arc::new(Mutex::new(None));
    let sink = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let (first, body) = read_body(&stream);
            let (status, ctype, out) = if first.starts_with("GET ") {
                ("404 Not Found", "application/json", "{}".to_string())
            } else {
                let (block, stop) = match tool_result(&body) {
                    Some(result) => {
                        *sink.lock().unwrap() = Some(result);
                        (json!({"type":"text","text":"done"}), "end_turn")
                    }
                    None => (call.clone(), "tool_use"),
                };
                if body.replace(' ', "").contains("\"stream\":true") {
                    ("200 OK", "text/event-stream", sse(&block, stop))
                } else {
                    let v = json!({"id":"m","type":"message","role":"assistant","model":"mock","content":[block],"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}});
                    ("200 OK", "application/json", v.to_string())
                }
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
        }
    });
    (port, seen)
}

struct Outcome {
    stdout: String,
    stderr: String,
    /// 模型收到的 tool_result。
    result: String,
}

struct Env {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Env {
    /// `os_tools`：PATH 內是否有 `bwrap` 與 `socat`。
    fn new(os_tools: bool) -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d141-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd", "home/.claude", "proj/.claude", "mem", "tmp", "bin"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join(MANAGED), "{}").unwrap();
        std::fs::write(root.join("proj/secret.txt"), SECRET).unwrap();
        let path = std::env::var_os("PATH").unwrap();
        for tool in ["bash", "sh", "cat", "touch", "git"] {
            if let Some(real) = std::env::split_paths(&path).map(|d| d.join(tool)).find(|p| p.is_file()) {
                symlink(real, root.join("bin").join(tool)).unwrap();
            }
        }
        if os_tools {
            for tool in ["bwrap", "socat"] {
                let p = root.join("bin").join(tool);
                std::fs::write(&p, "#!/bin/sh\nfor a; do last=$a; done\n[ \"$last\" = true ]\n").unwrap();
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        Self { _dir: dir, root }
    }

    fn write(&self, file: &str, settings: Value) -> &Self {
        std::fs::write(self.root.join(file), settings.to_string()).unwrap();
        self
    }

    fn sandbox(&self, file: &str, sandbox: Value) -> &Self {
        self.write(file, json!({"sandbox": sandbox}))
    }

    /// 最低層的使用者設定：放行 Bash，避免與權限詢問混淆。
    fn allow_bash(&self) -> &Self {
        self.write(USER_LOW, json!({"permissions": {"allow": ["Bash"]}}))
    }

    fn ommd(&self, args: &[&str], port: u16) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for k in [
            "OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE",
            "OMMD_SETTING_SOURCES", "OMMD_NONINTERACTIVE", "CLAUDE_CODE_AUTO_MODE_MODEL",
        ] {
            cmd.env_remove(k);
        }
        cmd.current_dir(self.root.join("proj"))
            .env("HOME", self.root.join("home"))
            // D-287：登記根目錄固定在本 tempdir，不觸碰真實家目錄（僅測試建置生效）。
            .env("OMMD_TEST_REGISTRY_ROOT", self.root.join("registry"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("PATH", self.root.join("bin"))
            .env("OMMD_MEMORY_DIR", self.root.join("mem"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.root.join(MANAGED))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .stdin(Stdio::null())
            .args(args)
            .output()
            .expect("spawn ommd")
    }

    /// 以 `ommd -p` 讓模型呼叫一次 Bash。
    fn bash(&self, command: &str, args: &[&str]) -> Outcome {
        let (port, seen) = start_stub(command);
        let out = self.ommd(&[&["-p", "run it"], args].concat(), port);
        let (stdout, stderr) = text(&out);
        assert_eq!(out.status.code(), Some(0), "stdout: {stdout}\nstderr: {stderr}");
        let result = seen.lock().unwrap().take().expect("應收到 tool_result");
        Outcome { stdout, stderr, result }
    }

    /// 執行 `touch <root>/<rel>`，回傳 (檔案是否建立, 結果)。
    fn touch(&self, rel: &str) -> (bool, Outcome) {
        let target = self.root.join(rel);
        let o = self.bash(&format!("touch {}", target.display()), &[]);
        (target.exists(), o)
    }
}

fn text(out: &Output) -> (String, String) {
    (String::from_utf8_lossy(&out.stdout).into(), String::from_utf8_lossy(&out.stderr).into())
}

/// 使用者層啟用 sandbox 並禁止讀取 secret.txt。
fn deny_read_env() -> (Env, String) {
    let env = Env::new(true);
    let secret = env.root.join("proj/secret.txt").display().to_string();
    env.write(USER_LOW, json!({
        "sandbox": {"enabled": true, "filesystem": {"denyRead": [secret]}},
        "permissions": {"allow": ["Bash"]},
    }));
    (env, format!("cat {secret}"))
}

/// 對照組：測試環境真的讀得到檔案；物件寫法照常合併且沒有警告。
#[test]
fn object_sections_merge_and_deny_read_applies() {
    let env = Env::new(true);
    env.allow_bash();
    let o = env.bash("cat secret.txt", &[]);
    assert!(o.result.contains(SECRET), "{}", o.result);

    let (env, cat) = deny_read_env();
    env.sandbox(PROJECT, json!({"filesystem": {}, "network": {}, "certificateMasking": {}}));
    let o = env.bash(&cat, &[]);
    assert!(!o.result.contains(SECRET), "{}", o.result);
    assert!(o.result.contains("sandbox.filesystem.denyRead"), "{}", o.result);
    assert!(!o.stderr.contains("必須是 JSON 物件"), "{}", o.stderr);
}

/// 內層區段寫成陣列時，任何一層都不得蓋掉使用者的 `denyRead`，且 stderr 有警告。
fn assert_array_section_rejected(section: &str) {
    let layers: [(&str, &[&str]); 5] = [
        (PROJECT, &[]),
        ("proj/.claude/settings.local.json", &[]),
        (USER, &[]),
        ("proj/ci.json", &["--settings", "ci.json"]),
        (MANAGED, &[]),
    ];
    for (file, args) in layers {
        for bad in [json!([]), json!([[], [], []])] {
            let (env, cat) = deny_read_env();
            env.sandbox(file, json!({ section: bad }));
            let o = env.bash(&cat, args);
            let case = format!("{file} {section}={bad}\nresult: {}\nstderr: {}", o.result, o.stderr);
            assert!(!o.result.contains(SECRET), "讀到被禁止的檔案：{case}");
            let name = Path::new(file).file_name().unwrap().to_str().unwrap();
            let warned = |l: &&str| l.contains(name) && l.contains("sandbox：") && l.contains("必須是 JSON 物件");
            assert_eq!(o.stderr.lines().filter(warned).count(), 1, "應有一行警告：{case}");
            assert!(!o.stdout.contains("必須是 JSON 物件"), "{}", o.stdout);
        }
    }
}

#[test]
fn array_filesystem_is_rejected_in_every_layer() {
    assert_array_section_rejected("filesystem");
}

#[test]
fn array_network_is_rejected_in_every_layer() {
    assert_array_section_rejected("network");
}

#[test]
fn array_certificate_masking_is_rejected_in_every_layer() {
    assert_array_section_rejected("certificateMasking");
}

#[test]
fn legacy_spelled_array_section_is_rejected() {
    let (env, cat) = deny_read_env();
    env.sandbox(PROJECT, json!({"certificate_masking": []}));
    let o = env.bash(&cat, &[]);
    assert!(!o.result.contains(SECRET), "{}", o.result);
    assert!(o.stderr.contains("必須是 JSON 物件"), "{}", o.stderr);
}

/// 舊寫法恰好一行警告並指出新鍵名；新寫法沒有警告。
fn assert_deprecation(o: &Outcome, key: &str, camel: &str) {
    let lines: Vec<&str> = o.stderr.lines().filter(|l| l.contains(DEPRECATED)).collect();
    if key == camel {
        assert!(lines.is_empty(), "{lines:?}");
    } else {
        assert_eq!(lines.len(), 1, "stderr: {}", o.stderr);
        assert!(lines[0].contains(key) && lines[0].contains(camel), "{}", lines[0]);
    }
    assert!(!o.stdout.contains(DEPRECATED), "{}", o.stdout);
}

#[test]
fn fail_if_unavailable_refuses_without_bwrap() {
    let env = Env::new(false);
    env.allow_bash().sandbox(USER, json!({"enabled": true}));
    assert!(env.touch("proj/m").0, "對照：沒有設定時照常執行");

    for file in [USER, MANAGED] {
        for key in ["failIfUnavailable", "fail_if_unavailable"] {
            let env = Env::new(false);
            env.allow_bash().sandbox(file, json!({"enabled": true, key: true}));
            let (ran, o) = env.touch("proj/m");
            assert!(!ran, "{file} {key}: 應拒絕執行；{}", o.result);
            assert!(o.result.contains("failIfUnavailable"), "{}", o.result);
            assert_deprecation(&o, key, "failIfUnavailable");
        }
    }
}

#[test]
fn excluded_commands_skip_write_check() {
    let env = Env::new(true);
    env.allow_bash().sandbox(USER, json!({"enabled": true}));
    let (ran, o) = env.touch("outside");
    assert!(!ran, "對照：未排除時不得寫入工作目錄外；{}", o.result);

    for key in ["excludedCommands", "excluded_commands"] {
        let env = Env::new(true);
        env.allow_bash().sandbox(USER, json!({"enabled": true, key: ["touch *"]}));
        let (ran, o) = env.touch("outside");
        assert!(ran, "{key}: 應放行；{}", o.result);
        assert_deprecation(&o, key, "excludedCommands");
    }
}

/// 兩層混用兩種寫法：純量以高層為準，陣列串接。
#[test]
fn mixed_spellings_follow_layer_precedence() {
    let (camel, snake) = ("failIfUnavailable", "fail_if_unavailable");
    for (user_key, project_key) in [(snake, camel), (camel, snake)] {
        for project_value in [true, false] {
            let env = Env::new(false);
            env.allow_bash()
                .sandbox(USER, json!({"enabled": true, user_key: !project_value}))
                .sandbox(PROJECT, json!({project_key: project_value}));
            let (ran, o) = env.touch("proj/m");
            assert_eq!(ran, !project_value, "{user_key}→{project_key}={project_value}；{}", o.result);
            assert!(!o.stderr.contains("無法解析"), "{}", o.stderr);
        }
    }
    for (user_key, project_key) in
        [("excluded_commands", "excludedCommands"), ("excludedCommands", "excluded_commands")]
    {
        let env = Env::new(true);
        env.allow_bash()
            .sandbox(USER, json!({"enabled": true, user_key: ["touch *"]}))
            .sandbox(PROJECT, json!({project_key: ["docker"]}));
        let (ran, o) = env.touch("outside");
        assert!(ran, "{user_key}→{project_key}；{}", o.result);
    }
}

#[test]
fn status_shows_all_four_keys_in_both_spellings() {
    let status = |sandbox: Value| {
        let env = Env::new(true);
        env.sandbox(USER, sandbox);
        let out = env.ommd(&["sandbox"], 1);
        assert_eq!(out.status.code(), Some(0));
        text(&out)
    };
    let (camel, camel_err) = status(json!({
        "enabled": true, "failIfUnavailable": true, "allowUnsandboxedCommands": true,
        "excludedCommands": ["docker"], "certificateMasking": {"paths": ["/fake/cert"]},
    }));
    let (snake, snake_err) = status(json!({
        "enabled": true, "fail_if_unavailable": true, "allow_unsandboxed_commands": true,
        "excluded_commands": ["docker"], "certificate_masking": {"paths": ["/fake/cert"]},
    }));
    for want in [
        "failIfUnavailable: true",
        "allowUnsandboxedCommands: true",
        "excludedCommands: docker",
        "certificateMasking.paths: /fake/cert",
        "網路尚未隔離，只檢查命令文字",
    ] {
        assert!(camel.contains(want), "缺少 {want}：{camel}");
    }
    assert_eq!(camel, snake);
    assert!(!camel_err.contains(DEPRECATED), "{camel_err}");
    assert_eq!(snake_err.matches(DEPRECATED).count(), 4, "{snake_err}");
}

/// 目錄下所有檔案與內容。
fn snapshot(dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        // D-187：ommd 登記目錄（狀態，非設定）排除；其祖先目錄只是它的父層，不列入比對，但仍遞迴
        if path.ends_with(".local/state/oh-my-moda/active") {
            continue;
        }
        if path.is_dir() {
            if !path.ends_with(".local/state/oh-my-moda") && !path.ends_with(".local/state") && !path.ends_with(".local") {
                out.insert(path.clone(), Vec::new());
            }
            snapshot(&path, out);
        } else {
            out.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
}

#[test]
fn enable_and_disable_fail_without_touching_files() {
    for flag in ["--enable", "--disable"] {
        let env = Env::new(true);
        env.sandbox(USER, json!({"enabled": false}));
        let files = || {
            let mut m = BTreeMap::new();
            for d in ["home", "proj"] {
                snapshot(&env.root.join(d), &mut m);
            }
            m
        };
        let before = files();
        let out = env.ommd(&["sandbox", flag], 1);
        let (stdout, stderr) = text(&out);
        assert_eq!(out.status.code(), Some(1), "{flag}: {stdout}{stderr}");
        assert!(stderr.contains("sandbox.enabled"), "{flag}: {stderr}");
        for word in ["已啟用", "已停用", "生效"] {
            assert!(!stdout.contains(word) && !stderr.contains(word), "{flag} {word}: {stdout}{stderr}");
        }
        assert_eq!(before, files(), "{flag} 不得變動檔案");
    }
}
