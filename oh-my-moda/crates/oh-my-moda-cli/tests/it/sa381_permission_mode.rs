//! REQ-332 第 1b 段：代理檔的 `permissionMode` 與信任（AC-332-08、09）。
//!
//! 隔離 HOME、本機 stub、假權杖。stub 依請求內容回覆：主會話委派 `zt`，子代理先寫 `out.txt`，
//! 再執行 `sh -c 'touch side.txt'`（`auto` 對工作目錄內的寫入直接放行，指令才會送分類器），
//! 權限分類器（`auto` 模式）一律回 allow。以檔案有沒有建立判定實際的權限模式。
//! 每次執行都先確認子代理真的嘗試寫入，「檔案不存在」才算是被擋下，不是代理沒有載入。

use crate::sa381_agent_files::{agent_call, agent_file, dirs, message, read_request, text, tool_use, write_file, BIN, SENTINEL};
use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const CLASSIFIER: &str = "You are a permission classifier";

fn reply(request: &Value) -> Value {
    let all = request.to_string();
    let answers = request["messages"].to_string().matches("\"tool_result\"").count();
    if all.contains(CLASSIFIER) {
        text("allow")
    } else if all.contains(SENTINEL) {
        match answers {
            0 => tool_use("write", json!({"path": "out.txt", "content": "x"})),
            1 => {
                let input = json!({"command": "sh -c 'touch side.txt'"});
                message(json!([{"type": "tool_use", "id": "tu2", "name": "bash", "input": input}]), "tool_use")
            }
            _ => text("end"),
        }
    } else if answers > 0 {
        text("end")
    } else {
        agent_call("zt")
    }
}

fn serve() -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (status, body) = match read_request(&mut stream) {
                Some(request) => {
                    let body = reply(&request).to_string();
                    sink.lock().unwrap().push(request);
                    ("200 OK", body)
                }
                None => ("404 Not Found", "{}".to_string()),
            };
            let length = body.len();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}");
        }
    });
    (port, requests)
}

struct Outcome {
    created: bool,
    /// 分類器收到子代理指令的次數；大於 0 代表子代理以 `auto` 執行。
    classified: usize,
    stderr: String,
}

/// 在 `work` 執行 `ommd -p go <args>`；子代理必須嘗試過寫入與指令。
fn run(args: &[&str], home: &Path, work: &Path, settings: &Value) -> Outcome {
    let settings_file = home.join("settings.json");
    write_file(&settings_file, &settings.to_string());
    let (port, requests) = serve();
    let out = Command::new(BIN)
        .args(["-p", "go"])
        .args(args)
        .env("HOME", home)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_TRUST_WORKSPACE")
        .env_remove("XDG_CONFIG_HOME")
        .current_dir(work)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let requests = requests.lock().unwrap();
    let is_classifier = |r: &&Value| r.to_string().contains(CLASSIFIER);
    let tried = requests.iter().filter(|r| !is_classifier(r) && r.to_string().contains(SENTINEL));
    assert!(tried.count() >= 3, "{args:?}：子代理沒有嘗試寫入與指令：{stderr}\n{requests:?}");
    let classified = requests.iter().filter(is_classifier).filter(|r| r.to_string().contains("side.txt")).count();
    Outcome { created: work.join("out.txt").exists(), classified, stderr }
}

fn zt(mode: &str) -> String {
    let line = if mode.is_empty() { String::new() } else { format!("permissionMode: {mode}\n") };
    agent_file("zt", "Zt test agent", &format!("tools: write, bash\n{line}"))
}

fn trust(home: &Path, dir: &Path) {
    let dir = dir.canonicalize().unwrap();
    write_file(&home.join(".config/ommd/trusted-folders"), &format!("{}\n", dir.display()));
}

/// 受信任的工作目錄，專案代理設 `agent`，主會話為 `main`（空字串＝不指定）。
fn trusted(main: &str, agent: &str, settings: &Value) -> Outcome {
    let (home, work) = dirs();
    trust(home.path(), work.path());
    write_file(&work.path().join(".claude/agents/zt.md"), &zt(agent));
    let args = if main.is_empty() { vec![] } else { vec!["--permission-mode", main] };
    run(&args, home.path(), work.path(), settings)
}

/// AC-332-08：`-p` 沒有人可以核准，`default`、`dontAsk`、`plan` 的寫入都不會執行。
/// 最後一欄是子代理有沒有經過分類器，用來分辨 `auto` 與 `acceptEdits`。
#[test]
fn mode_table_in_a_trusted_folder() {
    let rows = [
        // 主會話 default、dontAsk：套用代理的值
        ("", "", false, false),
        ("", "default", false, false),
        ("", "manual", false, false),
        ("", "acceptEdits", true, false),
        ("", "auto", true, true),
        ("", "plan", false, false),
        ("", "dontAsk", false, false),
        ("", "bypassPermissions", false, false),
        ("dontAsk", "", false, false),
        ("dontAsk", "manual", false, false),
        ("dontAsk", "acceptEdits", true, false),
        ("dontAsk", "bypassPermissions", false, false),
        // 其他模式：忽略代理的值
        ("bypassPermissions", "default", true, false),
        ("bypassPermissions", "plan", true, false),
        ("acceptEdits", "dontAsk", true, false),
        ("acceptEdits", "auto", true, false),
        ("auto", "acceptEdits", true, true),
        ("auto", "plan", true, true),
        ("plan", "acceptEdits", false, false),
        ("plan", "auto", false, false),
    ];
    for (main, agent, created, classified) in rows {
        let r = trusted(main, agent, &json!({}));
        let got = (r.created, r.classified > 0);
        assert_eq!(got, (created, classified), "主會話 {main:?}、代理 {agent:?}：{}", r.stderr);
        assert!(!r.stderr.contains("permissionMode"), "主會話 {main:?}、代理 {agent:?} 不該警告：{}", r.stderr);
    }
}

/// `auto` 停用時沿用主會話；沒有停用的對照組在 [`mode_table_in_a_trusted_folder`]。
#[test]
fn disabled_auto_keeps_the_main_mode() {
    let r = trusted("", "auto", &json!({"disableAutoMode": "disable"}));
    assert!(!r.created && r.classified == 0, "{}", r.stderr);
}

/// 無效的值只忽略該欄並警告；ommd 專有的 `accept` 也算無效，不能用來自動放行。
#[test]
fn invalid_values_are_ignored_with_a_warning() {
    for value in ["accept", "5", "nosuch"] {
        let r = trusted("", value, &json!({}));
        assert!(!r.created, "{value}：{}", r.stderr);
        assert_eq!(r.stderr.matches("無效").count(), 1, "{value}：{}", r.stderr);
    }
}

/// AC-332-09：未受信任或只信任上層時，不套用放寬的值並警告一次；同一份檔案放在使用者層會套用。
#[test]
fn untrusted_project_agents_cannot_loosen_the_mode() {
    for mode in ["acceptEdits", "auto"] {
        for main in ["default", "dontAsk"] {
            for parent_trusted in [false, true] {
                let (home, work) = dirs();
                if parent_trusted {
                    trust(home.path(), work.path());
                }
                let project = work.path().join("project");
                write_file(&project.join(".claude/agents/zt.md"), &zt(mode));
                let r = run(&["--permission-mode", main], home.path(), &project, &json!({}));
                let case = format!("{main}、{mode}、上層受信任 {parent_trusted}：{}", r.stderr);
                assert!(!r.created && r.classified == 0, "{case}");
                assert_eq!(r.stderr.matches("未套用").count(), 1, "{case}");
            }
            let (home, work) = dirs();
            write_file(&home.path().join(".claude/agents/zt.md"), &zt(mode));
            let r = run(&["--permission-mode", main], home.path(), work.path(), &json!({}));
            assert!(r.created, "使用者層 {main}、{mode}：{}", r.stderr);
        }
    }
}

/// 收緊的值不需要信任：主會話 `dontAsk` 以外的收緊在 `-p` 看不出差別，因此以沒有警告判定。
#[test]
fn harmless_values_apply_without_trust() {
    for mode in ["default", "manual", "plan", "dontAsk"] {
        let (home, work) = dirs();
        write_file(&work.path().join(".claude/agents/zt.md"), &zt(mode));
        let r = run(&[], home.path(), work.path(), &json!({}));
        assert!(!r.created && !r.stderr.contains("permissionMode"), "{mode}：{}", r.stderr);
    }
}

/// `--add-dir` 的資料夾必須自己受信任，`--trust-workspace` 只涵蓋工作目錄。
#[test]
fn add_dir_needs_its_own_trust() {
    for extra_trusted in [false, true] {
        let ((home, work), (extra, _)) = (dirs(), dirs());
        write_file(&extra.path().join(".claude/agents/zt.md"), &zt("acceptEdits"));
        if extra_trusted {
            trust(home.path(), extra.path());
        }
        let args = ["--trust-workspace", "--add-dir", extra.path().to_str().unwrap()];
        let r = run(&args, home.path(), work.path(), &json!({}));
        assert_eq!(r.created, extra_trusted, "{}", r.stderr);
        assert_eq!(r.stderr.contains("未套用"), !extra_trusted, "{}", r.stderr);
    }
    // 對照：同一份代理檔放在工作目錄，`--trust-workspace` 就足夠。
    let (home, work) = dirs();
    write_file(&work.path().join(".claude/agents/zt.md"), &zt("acceptEdits"));
    let r = run(&["--trust-workspace"], home.path(), work.path(), &json!({}));
    assert!(r.created, "{}", r.stderr);
}

/// 代理檔在 `.claude/agents` 的子目錄時，仍以專案資料夾判定信任。
#[test]
fn agent_in_a_subdirectory_uses_the_project_trust() {
    for project_trusted in [false, true] {
        let (home, work) = dirs();
        if project_trusted {
            trust(home.path(), work.path());
        }
        write_file(&work.path().join(".claude/agents/sub/zt.md"), &zt("acceptEdits"));
        let r = run(&[], home.path(), work.path(), &json!({}));
        assert_eq!(r.created, project_trusted, "{}", r.stderr);
    }
}
