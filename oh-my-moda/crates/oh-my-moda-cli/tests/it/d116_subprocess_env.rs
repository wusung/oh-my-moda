//! D-116：ommd 啟動的第三方子程序不得繼承使用者的金鑰環境變數。
//!
//! 六種子程序（Bash、hook、statusLine、stdio MCP、MCP 健康檢查、外掛安裝命令）
//! 都執行同一支探測腳本。腳本只寫出「哪些金鑰變數存在」與「一般變數是否與預期相同」，
//! 不寫出任何變數的值。金鑰皆為假值，只設在 ommd 子程序的環境；模型是本機 stub。
#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use oh_my_moda_config::env::SENSITIVE_ENV_VARS;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
const PROXY: &str = "http://127.0.0.1:9";
const CUSTOM: &str = "d116 custom value";
const EXPLICIT: &str = "explicit-from-mcp-config";

/// 預期清單；與產品清單分開寫，清單少了任何一個都會失敗。
const KEYS: [&str; 12] = [
    "OMMD_AUTH_TOKEN",
    "ANTHROPIC_AUTH_TOKEN",
    "OMMD_API_KEY",
    "ANTHROPIC_API_KEY",
    "MODA_API_KEY",
    "OMMD_REMOTE_KEY",
    "OMMD_REMOTE_KEYS",
    "OMD_REMOTE_KEY",
    "OMD_REMOTE_KEYS",
    "MCP_CLIENT_SECRET", // D-151（REQ-299 FR-299-12）
    "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE", // SA-376（REQ-327）：私鑰密碼
    "OMMD_TRUST_WORKSPACE", // D-113：單次信任，不是金鑰，但同樣不得傳入子程序
];

const GUARDED_PATH: &str = "PATH after the rm check";

struct Fixture {
    root: tempfile::TempDir,
}

/// 探測腳本的結果。
#[derive(Debug)]
struct Probe {
    leaked: Vec<String>,
    kept: Vec<String>,
    explicit: bool,
}

impl Fixture {
    fn new() -> Self {
        let fx = Self { root: tempfile::tempdir().unwrap() };
        std::fs::create_dir_all(fx.home().join(".claude")).unwrap();
        std::fs::create_dir_all(fx.work()).unwrap();
        std::fs::write(fx.script(), fx.probe_script()).unwrap();
        fx
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn work(&self) -> PathBuf {
        self.root.path().join("work")
    }

    fn script(&self) -> PathBuf {
        self.root.path().join("probe.sh")
    }

    fn result(&self) -> PathBuf {
        self.root.path().join("result")
    }

    fn command_line(&self) -> String {
        format!("sh '{}'", self.script().display())
    }

    /// 結果先寫暫存檔再改名，輪詢者不會讀到一半。
    fn probe_script(&self) -> String {
        let out = self.result().display().to_string();
        let mut s = String::from("{\n");
        for key in KEYS {
            s += &format!("[ -n \"${{{key}+x}}\" ] && echo 'leak {key}'\n");
        }
        // Bash 工具的 `PATH` 前面多一個 `rm` 攔截程式的目錄（D-256），其餘不變
        let path = std::env::var("PATH").unwrap();
        s += &format!("case \"${{PATH%%:*}}\" in */home/.ommd/rm-guard/*) [ \"${{PATH#*:}}\" = '{path}' ] && echo 'keep {GUARDED_PATH}' ;; esac\n");
        for (name, value) in self.plain_env() {
            s +=&format!("[ \"${name}\" = '{value}' ] && echo 'keep {name}'\n");
        }
        s += &format!("[ \"$ANTHROPIC_API_KEY\" = '{EXPLICIT}' ] && echo explicit\n");
        s + &format!("echo done\n}} > '{out}.tmp.'$$\nmv '{out}.tmp.'$$ '{out}'\n")
    }

    /// 必須原樣傳入子程序的一般變數。
    fn plain_env(&self) -> [(&'static str, String); 4] {
        [
            ("PATH", std::env::var("PATH").unwrap()),
            ("HOME", self.home().display().to_string()),
            ("HTTPS_PROXY", PROXY.to_string()),
            ("D116_CUSTOM", CUSTOM.to_string()),
        ]
    }

    /// 乾淨環境的 ommd，只帶一般變數與 `keys` 指定的假金鑰。
    fn ommd(&self, port: u16, keys: &[&str]) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.env_clear()
            .current_dir(self.work())
            .envs(self.plain_env())
            .envs(keys.iter().map(|k| (*k, fake(k))))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("NO_PROXY", "127.0.0.1") // `HTTPS_PROXY` 也用於 http 端點（REQ-327 FR-327-07）
            .env("OMMD_MODEL", "moda")
            .env("OMMD_MEMORY_DIR", self.root.path().join("memory"))
            .env("OMMD_SESSIONS_DIR", self.root.path().join("sessions"))
            .env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null());
        cmd
    }

    fn settings(&self, value: Value) {
        std::fs::write(self.home().join(".claude/settings.json"), value.to_string()).unwrap();
    }

    fn probe(&self) -> Probe {
        let text = std::fs::read_to_string(self.result()).expect("探測腳本沒有執行");
        assert!(text.ends_with("done\n"), "探測腳本沒有跑完：{text}");
        let pick = |prefix: &str| text.lines().filter_map(|l| l.strip_prefix(prefix)).map(String::from).collect();
        Probe { leaked: pick("leak "), kept: pick("keep "), explicit: text.lines().any(|l| l == "explicit") }
    }

    fn assert_scrubbed(&self) {
        self.assert_scrubbed_with("PATH");
    }

    fn assert_scrubbed_with(&self, path: &str) {
        let probe = self.probe();
        assert_eq!(probe.leaked, Vec::<String>::new(), "子程序看得到金鑰變數");
        assert_eq!(probe.kept, [path, "HOME", "HTTPS_PROXY", "D116_CUSTOM"], "一般變數沒有原樣傳入");
    }

    /// 設定明確給的 `ANTHROPIC_API_KEY` 收到設定的值，其他金鑰仍被移除。
    fn assert_only_explicit(&self) {
        let probe = self.probe();
        assert_eq!(probe.leaked, ["ANTHROPIC_API_KEY"], "只應有設定明確給的變數");
        assert!(probe.explicit, "ANTHROPIC_API_KEY 不是設定給的值");
    }
}

fn fake(key: &str) -> String {
    format!("inherited-fake-{key}")
}

fn assert_success(out: &Output) {
    assert!(
        out.status.success(),
        "ommd 失敗：{:?}\nstdout: {}\nstderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

// ---- 模型 stub ----

fn message(content: Value, stop_reason: &str) -> String {
    json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [content], "stop_reason": stop_reason,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text(t: &str) -> String {
    message(json!({"type": "text", "text": t}), "end_turn")
}

fn tool_use(name: &str, input: Value) -> String {
    message(json!({"type": "tool_use", "id": "toolu_1", "name": name, "input": input}), "tool_use")
}

/// 讀一個請求，回傳小寫的標頭區。
fn read_head(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = stream.read(&mut tmp).unwrap_or(0);
        buf.extend_from_slice(&tmp[..n]);
        let all = String::from_utf8_lossy(&buf);
        let head = all.split("\r\n\r\n").next().unwrap_or("").to_string();
        let len: usize = head
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if n == 0 || (all.contains("\r\n\r\n") && buf.len() >= head.len() + 4 + len) {
            return head;
        }
    }
}

/// 依序回覆 `script`；回傳 port 與各 POST 帶的 `x-api-key`。GET /v1/models 回 404，不佔腳本。
fn start_model(script: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let keys = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&keys);
    std::thread::spawn(move || {
        let mut script = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let head = read_head(&mut stream);
            let (status, body) = if head.starts_with("POST ") {
                let key = head.lines().find_map(|l| l.strip_prefix("x-api-key: ")).unwrap_or("").to_string();
                seen.lock().unwrap().push(key);
                ("200 OK", script.next().unwrap_or_else(|| text("(script exhausted)")))
            } else {
                ("404 Not Found", "{}".to_string())
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (port, keys)
}

fn print_mode(cmd: &mut Command) -> &mut Command {
    cmd.args(["-p", "go", "--permission-prompts", "auto", "--tools", "default"])
}

// ---- 清單 ----

#[test]
fn product_list_matches_expected_keys() {
    let mut product = SENSITIVE_ENV_VARS.to_vec();
    let mut expected = KEYS.to_vec();
    product.sort_unstable();
    expected.sort_unstable();
    assert_eq!(product, expected);
}

// ---- 六種子程序 ----

/// 同時驗證主行程仍以環境變數的金鑰送出模型請求。
#[test]
fn bash_tool_does_not_inherit_keys_but_model_request_uses_them() {
    let fx = Fixture::new();
    let (port, sent) = start_model(vec![tool_use("bash", json!({"command": fx.command_line()})), text("ok")]);
    assert_success(&print_mode(&mut fx.ommd(port, &KEYS)).output().unwrap());
    fx.assert_scrubbed_with(GUARDED_PATH);
    let sent = sent.lock().unwrap();
    assert!(sent.len() >= 2, "應有兩次以上的模型請求，實際 {}", sent.len());
    assert!(sent.iter().all(|k| *k == fake("OMMD_AUTH_TOKEN")), "模型請求沒有帶環境變數的金鑰");
}

#[test]
fn model_request_still_uses_moda_api_key() {
    let fx = Fixture::new();
    let (port, sent) = start_model(vec![text("ok")]);
    assert_success(&print_mode(&mut fx.ommd(port, &["MODA_API_KEY"])).output().unwrap());
    let sent = sent.lock().unwrap();
    assert!(!sent.is_empty() && sent.iter().all(|k| *k == fake("MODA_API_KEY")), "模型請求沒有帶 MODA_API_KEY");
}

#[test]
fn hook_does_not_inherit_keys() {
    let fx = Fixture::new();
    let hook = json!({"type": "command", "command": fx.command_line()});
    fx.settings(json!({"hooks": {"Stop": [{"hooks": [hook]}]}}));
    let (port, _) = start_model(vec![text("ok")]);
    assert_success(&print_mode(&mut fx.ommd(port, &KEYS)).output().unwrap());
    fx.assert_scrubbed();
}

#[test]
fn status_line_does_not_inherit_keys() {
    let fx = Fixture::new();
    fx.settings(json!({"statusLine": {"type": "command", "command": fx.command_line()}}));
    let mut cmd = fx.ommd(9, &KEYS);
    cmd.arg("--interactive").env("OMMD_TRUST_WORKSPACE", "1");
    run_in_pty_until(cmd, &fx.result());
    fx.assert_scrubbed();
}

/// 連上假 MCP 伺服器並呼叫工具；伺服器啟動前先跑探測腳本。
fn run_mcp_session(fx: &Fixture, env: Value) {
    let start = format!("{}; exec python3 -I '{FAKE_MCP}'", fx.command_line());
    let config = fx.root.path().join("mcp.json");
    let servers = json!({"mcpServers": {"t": {"command": "sh", "args": ["-c", start], "env": env}}});
    std::fs::write(&config, servers.to_string()).unwrap();
    let call = json!({"operation": "call_tool", "server_name": "t", "tool_name": "echo", "tool_args": {"text": "hi"}});
    let (port, _) = start_model(vec![tool_use("mcp", call), text("ok")]);
    let out = print_mode(&mut fx.ommd(port, &KEYS)).arg("--mcp-config").arg(&config).output().unwrap();
    assert_success(&out);
}

#[test]
fn stdio_mcp_server_does_not_inherit_keys() {
    let fx = Fixture::new();
    run_mcp_session(&fx, json!({}));
    fx.assert_scrubbed();
}

#[test]
fn stdio_mcp_server_receives_key_set_in_its_env() {
    let fx = Fixture::new();
    run_mcp_session(&fx, json!({"ANTHROPIC_API_KEY": EXPLICIT}));
    fx.assert_only_explicit();
}

/// 以 `ommd mcp get` 觸發健康檢查，回傳 stdout。`tail` 接在探測腳本之後。
fn run_health_check(fx: &Fixture, env: Value, tail: &str) -> String {
    // 探針腳本執行後（tail 為額外條件），以 exec 換成會完成交握的 stdio stub（REQ-319 FR-319-13：可達需完成 initialize）。
    let stub = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
    // tail 是 exec 前的閘門（例如金鑰判斷）；閘門失敗時不 exec，伺服器不會完成交握。
    let start = format!("{}; {tail}exec python3 -I '{stub}' normal", fx.command_line());
    let server = json!({"type": "stdio", "command": "sh", "args": ["-c", start], "env": env, "approved": true});
    let config = json!({"mcpServers": {"t": server}});
    std::fs::write(fx.home().join(".claude.json"), config.to_string()).unwrap();
    let out = fx.ommd(9, &KEYS).args(["mcp", "get", "t"]).output().unwrap();
    assert_success(&out);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn mcp_health_check_does_not_inherit_keys() {
    let fx = Fixture::new();
    run_health_check(&fx, json!({}), "");
    fx.assert_scrubbed();
}

/// 沒有金鑰就失敗的伺服器，在 `env` 明寫金鑰後健康檢查要判定可達。
#[test]
fn mcp_health_check_receives_key_set_in_its_env() {
    let fx = Fixture::new();
    let tail = format!("[ \"$ANTHROPIC_API_KEY\" = '{EXPLICIT}' ] && ");
    let stdout = run_health_check(&fx, json!({"ANTHROPIC_API_KEY": EXPLICIT}), &tail);
    fx.assert_only_explicit();
    assert!(stdout.contains("健康檢查：可達"), "{stdout}");
}

#[test]
fn plugin_install_command_does_not_inherit_keys() {
    let fx = Fixture::new();
    let plugin = fx.root.path().join("d116-plugin");
    std::fs::create_dir_all(&plugin).unwrap();
    let skill = format!("---\nname: d116-plugin\ndescription: d116\ninstall: {}\n---\nbody\n", fx.command_line());
    std::fs::write(plugin.join("SKILL.md"), skill).unwrap();
    let out = fx.ommd(9, &KEYS).args(["plugin", "install", "--json"]).arg(&plugin).output().unwrap();
    assert_success(&out);
    fx.assert_scrubbed();
}

// ---- pty ----

/// 在 pty 執行 `cmd`，等到 `file` 出現（最多 20 秒）後終止。
fn run_in_pty_until(cmd: Command, file: &Path) {
    let (master, slave) = pty::open(Some((100, 30)));
    let _child = pty::spawn(cmd, &slave); // 丟棄時終止並回收
    drop(slave);
    // 持續讀走輸出，避免 pty 緩衝塞滿而卡住 ommd。
    let mut reader = master.try_clone().unwrap();
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while reader.read(&mut buf).is_ok_and(|n| n > 0) {}
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    while !file.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
}
