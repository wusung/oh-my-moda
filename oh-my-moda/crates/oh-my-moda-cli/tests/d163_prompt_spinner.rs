//! D-163：工具等待使用者輸入時，轉圈動畫不得蓋掉提示行與輸入中的文字。
//!
//! 以 tmux 還原後的「畫面內容」判定，不看輸出位元流。每個測試用獨立的 tmux server（`-L`）、
//! 隔離 HOME 與 127.0.0.1 stub；沒有 tmux 時印出略過原因。
//! 每個案例在固定底部區（`Bar`）與逐行輸出（`Plain`，`TERM=dumb`）各跑一次。
#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const STEP: Duration = Duration::from_secs(30);
/// 驗收條件的等待時間：動畫每 100 ms 重畫，修正前早已蓋掉提示。
const IDLE: Duration = Duration::from_millis(3200);
const FEEDBACK: &str = "Tell the model what to change (Enter to skip): ";

#[derive(Clone, Copy, Debug, PartialEq)]
enum View {
    Bar,
    Plain,
}
const VIEWS: [View; 2] = [View::Bar, View::Plain];

fn tmux_bin() -> Option<PathBuf> {
    let found = std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join("tmux")).find(|p| p.is_file());
    if found.is_none() {
        eprintln!("SKIP d163_prompt_spinner：PATH 內沒有 tmux，無法擷取畫面");
    }
    found
}

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

type Bodies = Arc<Mutex<Vec<Value>>>;

/// 模型 stub：依序回覆 `replies`，用完後回文字 `END-<n>`。
fn stub(replies: Vec<Value>) -> (u16, Bodies) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies = Bodies::default();
    let seen = bodies.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let Some((head, body)) = read_request(&mut stream) else { continue };
            if !head.starts_with("POST ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            let mut seen = seen.lock().unwrap();
            let n = seen.len();
            seen.push(serde_json::from_str(&body).unwrap());
            drop(seen);
            let content = replies.get(n).cloned().unwrap_or_else(|| json!({"type": "text", "text": format!("END-{n}")}));
            let stop = if content["type"] == "tool_use" { "tool_use" } else { "end_turn" };
            let reply = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": [content],
                               "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
            .to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            );
        }
    });
    (port, bodies)
}

/// tmux 視窗內執行的互動 ommd。
struct Screen {
    tmux: PathBuf,
    socket: String,
    home: tempfile::TempDir,
    bodies: Bodies,
    view: View,
}

impl Screen {
    /// 啟動 ommd 並送出 `go`；`setup` 在啟動前準備工作目錄。
    fn turn(tmux: &Path, view: View, args: &str, replies: Vec<Value>, setup: impl FnOnce(&Path)) -> Self {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let home = tempfile::Builder::new().prefix("ommd-d163-").tempdir().unwrap();
        let root = home.path().to_path_buf();
        std::fs::create_dir_all(root.join("work")).unwrap();
        std::fs::create_dir_all(root.join("tmp")).unwrap();
        std::fs::write(root.join("managed.json"), "{}").unwrap();
        std::fs::write(root.join("tmux.conf"), "set -g status off\nset -g escape-time 0\n").unwrap();
        setup(&root);
        let (port, bodies) = stub(replies);
        let socket = format!("d163-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst));
        let term = if view == View::Bar { "screen" } else { "dumb" };
        let command = format!(
            "exec timeout --foreground 120 env -i PATH=\"$PATH\" HOME='{h}' TERM={term} LC_ALL=C.UTF-8 NO_PROXY=127.0.0.1 \
             OMMD_SESSIONS_DIR='{h}/sessions' OMMD_MEMORY_DIR='{h}/memory' OMMD_MANAGED_SETTINGS_FILE='{h}/managed.json' \
             OMMD_TMPDIR='{h}/tmp' OMMD_TRUST_WORKSPACE=1 OMMD_BASE_URL=http://127.0.0.1:{port} OMMD_AUTH_TOKEN=test-fake-token OMMD_MODEL=stub {BIN} --interactive {args}",
            h = root.display()
        );
        let screen = Self { tmux: tmux.to_path_buf(), socket, home, bodies, view };
        let (conf, work) = (root.join("tmux.conf"), root.join("work"));
        screen.tmux(&[
            "-u", "-f", conf.to_str().unwrap(), "new-session", "-d", "-x", "150", "-y", "50", "-c", work.to_str().unwrap(), &command,
        ]);
        screen.wait("輸入提示符", |s| s.contains('❯'));
        screen.keys(&["go", "Enter"]);
        screen
    }

    fn tmux(&self, args: &[&str]) -> String {
        let out = Command::new(&self.tmux).args(["-L", &self.socket]).args(args).env_remove("TMUX").output().unwrap();
        assert!(out.status.success(), "tmux {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn keys(&self, keys: &[&str]) {
        self.tmux(&[&["send-keys"], keys].concat());
    }

    fn text(&self) -> String {
        self.tmux(&["capture-pane", "-p", "-J"])
    }

    fn wait(&self, what: &str, ok: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let text = self.text();
            if ok(&text) {
                return text;
            }
            assert!(start.elapsed() < STEP, "{:?}：等不到「{what}」，畫面：\n{text}", self.view);
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 等第 `n` 個模型請求，回傳最後一則 user 訊息的內容。
    fn request(&self, n: usize) -> String {
        self.wait(&format!("第 {n} 個請求"), |_| self.bodies.lock().unwrap().len() >= n);
        let bodies = self.bodies.lock().unwrap();
        let messages = bodies[n - 1]["messages"].as_array().unwrap();
        messages.iter().rev().find(|m| m["role"] == "user").unwrap()["content"].to_string()
    }

    /// 等到提示被處理後，停留 [`IDLE`]，期間每次擷取都必須看得到 `expected` 且沒有動畫列。
    fn stays_visible(&self, expected: &[&str]) {
        // 提示已被印出才開始計時：以模型請求數不變、工具已開始為前提，最多等一個動畫週期。
        std::thread::sleep(Duration::from_millis(300));
        let start = Instant::now();
        while start.elapsed() < IDLE {
            let text = self.text();
            for want in expected {
                assert!(text.contains(want), "{:?}：{:?} 後看不到 {want:?}，畫面：\n{text}", self.view, start.elapsed());
            }
            assert_eq!(spinner_rows(&text), Vec::<&str>::new(), "{:?}：等待輸入時出現動畫列，畫面：\n{text}", self.view);
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = Command::new(&self.tmux).args(["-L", &self.socket, "kill-server"]).output();
    }
}

/// 含動畫的列：`⠋ Bash (3s)`（可能接在其他文字之後）。
fn spinner_rows(text: &str) -> Vec<&str> {
    let row = regex::Regex::new(r"[⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏] \S+ \(").unwrap();
    text.lines().filter(|l| row.is_match(l)).collect()
}

fn plan_turn(tmux: &Path, view: View) -> Screen {
    let plan = tool("t1", "ExitPlanMode", json!({"plan": "PLAN-BODY"}));
    let screen = Screen::turn(tmux, view, "--permission-mode plan", vec![plan], |_| {});
    screen.request(1);
    screen.wait("選單", |s| s.contains("3. keep-planning"));
    screen
}

/// AC 1、2：選單與意見欄等待 3 秒以上仍完整可見，意見完整送到模型。
#[test]
fn plan_menu_and_feedback_stay_visible() {
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        let screen = plan_turn(&tmux, view);
        screen.stays_visible(&["PLAN-BODY", "Would you like to proceed?", "❯ 1. accept-auto", "2. accept-manual", "3. keep-planning"]);
        screen.keys(&["3"]);
        screen.stays_visible(&[FEEDBACK.trim_end(), "❯ 3. keep-planning"]);
        screen.keys(&["-l", "use-less-code"]);
        screen.stays_visible(&[&format!("{FEEDBACK}use-less-code")]);
        screen.keys(&["Enter"]);
        let result = screen.request(2);
        assert!(result.contains("keep_planning") && result.contains("use-less-code"), "{view:?}：{result}");
        let text = screen.wait("回合結束", |s| s.contains("END-1"));
        assert_eq!(spinner_rows(&text), Vec::<&str>::new(), "{view:?}：殘留動畫列，畫面：\n{text}");
    }
}

/// AC 2：等待後以方向鍵核准，結果不變。
#[test]
fn plan_menu_still_approves_after_waiting() {
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        let screen = plan_turn(&tmux, view);
        std::thread::sleep(IDLE);
        screen.keys(&["Down"]);
        screen.stays_visible(&["Would you like to proceed?", "  1. accept-auto", "❯ 2. accept-manual", "  3. keep-planning"]);
        screen.keys(&["Enter"]);
        let result = screen.request(2);
        assert!(result.contains("plan_approved") && result.contains("Manual"), "{view:?}：{result}");
        let text = screen.wait("回合結束", |s| s.contains("END-1"));
        assert_eq!(spinner_rows(&text), Vec::<&str>::new(), "{view:?}：殘留動畫列，畫面：\n{text}");
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "init.defaultBranch=main"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
}

/// AC 3：進入外部 worktree、移除有變更的 worktree。
#[test]
fn worktree_prompts_stay_visible() {
    const ENTER: &str = "是否允許進入？[y/N]:";
    const REMOVE: &str = "是否仍要移除？[y/N]:";
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        // 路徑在啟動後才知道：以相對工作目錄的 `../outside` 指定。
        let replies = vec![
            tool("t1", "EnterWorktreeTool", json!({"path": "../outside"})),
            // 移除的詢問只出現在 `name` 建立的 worktree（FR-189-18）。
            tool("t2", "EnterWorktreeTool", json!({"name": "made"})),
            tool("t3", "bash", json!({"command": "touch dirty"})),
            tool("t4", "ExitWorktreeTool", json!({})),
        ];
        let args = "--permission-prompts auto --allowedTools 'Bash(touch dirty)'";
        let screen = Screen::turn(&tmux, view, args, replies, |root| {
            let work = root.join("work");
            git(&work, &["init", "-q"]);
            git(&work, &["commit", "-q", "--allow-empty", "-m", "init"]);
            git(&work, &["worktree", "add", "-q", "../outside"]);
        });
        screen.request(1);
        screen.stays_visible(&[ENTER]);
        screen.keys(&["-l", "y"]);
        screen.stays_visible(&[&format!("{ENTER} y")]);
        screen.keys(&["Enter"]);
        let result = screen.request(2);
        assert!(result.contains("Switched to existing worktree"), "{view:?}：{result}");
        screen.request(4);
        screen.stays_visible(&[REMOVE]);
        screen.keys(&["-l", "n"]);
        screen.stays_visible(&[&format!("{REMOVE} n")]);
        screen.keys(&["Enter"]);
        let result = screen.request(5);
        assert!(result.contains("cancelled by user"), "{view:?}：{result}");
        let dirty = screen.home.path().join("outside/.claude/worktrees/worktree-made/dirty");
        assert!(dirty.exists(), "{view:?}：worktree 不得移除");
    }
}

/// AC 3、4：子代理的權限詢問出現在外層 `Agent` 動畫期間；回答後工具仍在執行，動畫恢復並更新秒數。
#[test]
fn subagent_permission_prompt_pauses_then_resumes_spinner() {
    const ASK: &str = "Allow this action? [y/n]:";
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        let replies = vec![
            tool("t1", "Agent", json!({"description": "run it", "prompt": "run it"})),
            tool("t2", "bash", json!({"command": "sleep 4; touch ran"})),
        ];
        let screen = Screen::turn(&tmux, view, "", replies, |_| {});
        screen.request(2);
        screen.wait("詢問", |s| s.contains("Permission required for: "));
        screen.stays_visible(&["sleep 4; touch ran", ASK]);
        screen.keys(&["-l", "y"]);
        screen.stays_visible(&[&format!("{ASK} y")]);
        screen.keys(&["Enter"]);
        let secs = |s: &str| {
            let row = regex::Regex::new(r"(?m)^[⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏] Agent \((\d+)s\)").unwrap();
            row.captures(s).map(|c| c[1].parse::<u64>().unwrap())
        };
        let first = secs(&screen.wait("動畫恢復", |s| secs(s).is_some())).unwrap();
        assert!(first >= 6, "{view:?}：秒數包含等待時間：{first}");
        let text = screen.wait("秒數更新", |s| secs(s).is_some_and(|n| n > first));
        assert!(text.contains(&format!("{ASK} y")), "{view:?}：恢復後不得清掉提示行，畫面：\n{text}");
        let text = screen.wait("回合結束", |s| s.contains("END-3"));
        assert!(screen.home.path().join("work/ran").exists(), "{view:?}");
        assert_eq!(spinner_rows(&text), Vec::<&str>::new(), "{view:?}：殘留動畫列，畫面：\n{text}");
    }
}

/// AC 4：一般工具執行超過 1 秒時照常顯示動畫與秒數，結束後清掉。
#[test]
fn ordinary_tool_still_shows_spinner() {
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        let replies = vec![tool("t1", "bash", json!({"command": "sleep 3; echo TOOL_$((40+2))"}))];
        let screen = Screen::turn(&tmux, view, "--allowed-tools Bash --permission-mode acceptEdits", replies, |_| {});
        screen.wait("動畫 1 秒", |s| spinner_rows(s).iter().any(|r| r.contains("Bash (1s)")));
        screen.wait("動畫 2 秒", |s| spinner_rows(s).iter().any(|r| r.contains("Bash (2s)")));
        let text = screen.wait("回合結束", |s| s.contains("END-1"));
        assert!(text.contains("TOOL_42"), "{view:?}：{text}");
        assert_eq!(spinner_rows(&text), Vec::<&str>::new(), "{view:?}：殘留動畫列，畫面：\n{text}");
    }
}

/// 中斷後：`prompt` 那一行保留、沒有殘留動畫列，下一則訊息成為第 `n` 個請求。
fn assert_interrupted(screen: &Screen, prompt: &str, n: usize) {
    let view = screen.view;
    screen.wait("中斷", |s| s.contains("Interrupted"));
    std::thread::sleep(Duration::from_millis(500));
    let text = screen.text();
    assert!(text.contains(prompt), "{view:?}：提示行被清掉，畫面：\n{text}");
    assert_eq!(spinner_rows(&text), Vec::<&str>::new(), "{view:?}：殘留動畫列，畫面：\n{text}");
    screen.keys(&["next-message", "Enter"]);
    assert!(screen.request(n).contains("next-message"), "{view:?}");
}

/// AC 5：意見欄按 Ctrl+C。ExitPlanMode 同步等待輸入，按 Enter 後回合才中斷（修正前即如此），
/// 且不印出工具結果。
#[test]
fn interrupt_in_plan_feedback_leaves_no_spinner() {
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        let screen = plan_turn(&tmux, view);
        screen.keys(&["3"]);
        screen.wait("意見欄", |s| s.contains(FEEDBACK.trim_end()));
        screen.keys(&["-l", "half"]);
        screen.wait("輸入可見", |s| s.contains(&format!("{FEEDBACK}half")));
        screen.keys(&["C-c"]);
        screen.stays_visible(&[&format!("{FEEDBACK}half^C")]);
        screen.keys(&["Enter"]);
        let text = screen.wait("中斷", |s| s.contains("Interrupted"));
        assert!(!text.contains('⎿'), "{view:?}：中斷後不印工具結果，畫面：\n{text}");
        assert_interrupted(&screen, &format!("{FEEDBACK}half^C"), 2);
    }
}

/// AC 5：子代理的權限詢問按 Ctrl+C：回合立即中斷。
#[test]
fn interrupt_in_permission_prompt_leaves_no_spinner() {
    let Some(tmux) = tmux_bin() else { return };
    for view in VIEWS {
        let replies = vec![
            tool("t1", "Agent", json!({"description": "run it", "prompt": "run it"})),
            tool("t2", "bash", json!({"command": "touch ran"})),
        ];
        let screen = Screen::turn(&tmux, view, "", replies, |_| {});
        screen.wait("詢問", |s| s.contains("[y/n]:"));
        std::thread::sleep(Duration::from_millis(500));
        screen.keys(&["C-c"]);
        assert_interrupted(&screen, "[y/n]:", 3);
        assert!(!screen.home.path().join("work/ran").exists(), "{view:?}：不得執行");
    }
}
