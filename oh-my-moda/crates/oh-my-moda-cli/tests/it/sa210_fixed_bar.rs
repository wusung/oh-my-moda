//! SA-210（REQ-207 FR-207-11／14）：固定底部區，以 tmux 的「畫面內容」判定，不看輸出位元流。
//!
//! 每個測試用獨立的 tmux server（`-L`）與隔離 HOME，模型是 127.0.0.1 stub；
//! 沒有 tmux 時印出略過原因。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const MODE_LINE: &str = "  ⏸ manual mode on (shift+tab to cycle)";
const WAIT: Duration = Duration::from_secs(20);

fn tmux_bin() -> Option<PathBuf> {
    let found = std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join("tmux")).find(|p| p.is_file());
    if found.is_none() {
        eprintln!("SKIP sa210_fixed_bar：PATH 內沒有 tmux，無法擷取畫面");
    }
    found
}

/// 模型 stub：依序回覆 `replies`（最後一則重複使用）；`hold` 為真時扣住第 `hold_from` 則起的回覆。
struct Stub {
    port: u16,
    hold: Arc<AtomicBool>,
    bodies: Arc<Mutex<Vec<String>>>,
}

fn text(t: &str) -> serde_json::Value {
    serde_json::json!([{ "type": "text", "text": t }])
}

fn read_request(stream: &mut std::net::TcpStream) -> String {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let s = String::from_utf8_lossy(&buf).into_owned();
        let Some((head, _)) = s.split_once("\r\n\r\n") else { continue };
        let len = head.to_lowercase().lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= head.len() + 4 + len.unwrap_or(0usize) {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn stub(replies: Vec<serde_json::Value>, hold_from: usize) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hold = Arc::new(AtomicBool::new(true));
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let (h, b, count, replies) = (hold.clone(), bodies.clone(), Arc::new(AtomicUsize::new(0)), Arc::new(replies));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (h, b, count, replies) = (h.clone(), b.clone(), count.clone(), replies.clone());
            std::thread::spawn(move || {
                let mut stream = stream;
                let req = read_request(&mut stream);
                let (status, body) = if req.starts_with("POST") {
                    b.lock().unwrap().push(req);
                    let n = count.fetch_add(1, Ordering::SeqCst);
                    let start = Instant::now();
                    while n >= hold_from && h.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(60) {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    let content = replies[n.min(replies.len() - 1)].clone();
                    let tool = content.as_array().unwrap().iter().any(|c| c["type"] == "tool_use");
                    let body = serde_json::json!({
                        "id": "msg", "type": "message", "role": "assistant", "model": "moda", "content": content,
                        "stop_reason": if tool { "tool_use" } else { "end_turn" },
                        "usage": { "input_tokens": 10, "output_tokens": 2100 },
                    });
                    ("200 OK", body.to_string())
                } else {
                    ("404 Not Found", "{}".to_string())
                };
                let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    Stub { port, hold, bodies }
}

/// 一個 tmux 視窗：先開 shell，再於其中執行 ommd（可驗證離開後 shell 正常）。
struct Screen {
    tmux: PathBuf,
    socket: String,
    _home: tempfile::TempDir,
}

impl Screen {
    fn start(tmux: PathBuf, port: u16, settings: serde_json::Value, args: &str) -> Self {
        Self::launch(tmux, port, settings, &format!("{BIN} --interactive {args}"))
    }

    fn launch(tmux: PathBuf, port: u16, settings: serde_json::Value, command: &str) -> Self {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
        std::fs::create_dir_all(home.path().join("work")).unwrap();
        std::fs::write(home.path().join(".ommd/settings.json"), settings.to_string()).unwrap();
        let conf = home.path().join("tmux.conf");
        std::fs::write(&conf, "set -g status off\nset -g escape-time 0\n").unwrap();
        let socket = format!("sa210-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst));
        let shell = format!(
            "timeout --foreground 120 env -i PATH=\"$PATH\" HOME='{h}' TERM=screen LC_ALL=C.UTF-8 PS1='SH> ' OMMD_SESSIONS_DIR='{h}/sessions' \
             OMMD_BASE_URL=http://127.0.0.1:{port} OMMD_AUTH_TOKEN=test-fake-token OMMD_MODEL=moda OMMD_TRUST_WORKSPACE=1 sh",
            h = home.path().display()
        );
        let screen = Screen { tmux, socket, _home: home };
        let (conf, work) = (conf.to_string_lossy().into_owned(), screen._home.path().join("work"));
        screen.tmux(&["-u", "-f", &conf, "new-session", "-d", "-x", "120", "-y", "40", "-c", work.to_str().unwrap(), &shell]);
        screen.wait("shell", |s| s.iter().any(|l| l.starts_with("SH>")));
        screen.keys(&[command, "Enter"]);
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

    /// 一次寫入多行，不帶 bracketed paste 標記（`-r`：保留 LF）。
    fn burst(&self, text: &str) {
        self.tmux(&["set-buffer", text]);
        self.tmux(&["paste-buffer", "-r"]);
    }

    /// 目前畫面，每列一個元素（含空白列）。
    fn rows(&self) -> Vec<String> {
        self.tmux(&["capture-pane", "-p"]).lines().map(|l| l.trim_end().to_string()).collect()
    }

    fn wait(&self, what: &str, ok: impl Fn(&[String]) -> bool) -> Vec<String> {
        let start = Instant::now();
        loop {
            let rows = self.rows();
            if ok(&rows) {
                return rows;
            }
            assert!(start.elapsed() < WAIT, "等不到「{what}」，畫面：\n{}", rows.join("\n"));
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn wait_bar(&self, what: &str, cols: usize, input: &str) -> Vec<String> {
        self.wait(what, |rows| bar_error(rows, cols, input).is_none())
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = Command::new(&self.tmux).args(["-L", &self.socket, "kill-server"]).output();
    }
}

/// 最後 6 列必須是：進度列、分隔線、輸入列、分隔線、狀態列、模式列；其上不得有模式列。
/// 模式列只在工作中（進度列有字）帶 `esc to interrupt`（FR-315-10）。
fn bar_error(rows: &[String], cols: usize, input: &str) -> Option<String> {
    let Some(at) = rows.len().checked_sub(6) else { return Some("畫面不足 6 列".into()) };
    let (above, bar) = rows.split_at(at);
    let divider = "─".repeat(cols);
    if bar[1] != divider || bar[3] != divider {
        return Some("分隔線不符".into());
    }
    if bar[2] != format!("❯ {input}").trim_end() {
        return Some(format!("輸入列不符：{:?}", bar[2]));
    }
    let hint = if bar[0].is_empty() { "" } else { " · esc to interrupt" };
    if bar[4].is_empty() || bar[5] != format!("{MODE_LINE}{hint}") {
        return Some("狀態列或模式列不符".into());
    }
    above.iter().any(|l| l.contains(MODE_LINE) || l.contains(&divider)).then(|| "底部區殘留在對話區".into())
}

/// 只看最後 6 列（逐行輸出留在對話區的舊分隔線不算殘留）。
fn last_bar_ok(rows: &[String], input: &str) -> bool {
    rows.len() > 6 && bar_error(&rows[rows.len() - 6..], 120, input).is_none()
}

fn assert_bar(rows: &[String], cols: usize, input: &str) {
    if let Some(e) = bar_error(rows, cols, input) {
        panic!("{e}；畫面：\n{}", rows.join("\n"));
    }
}

/// 進度列（FR-207-05），尚未收到模型回應：`<符號> <動詞>…`。
fn is_waiting(row: &str) -> bool {
    regex::Regex::new(r"^[·✢*✶✻✽] \S+…$").unwrap().is_match(row)
}

/// 進度列，已收到回應：`<符號> <動詞>… (12s · ↓ 2.1k tokens)`（stub 每則回應都是 2100 tokens）。
fn is_receiving(row: &str) -> bool {
    regex::Regex::new(r"^[·✢*✶✻✽] \S+… \((\d+m )?\d+s · ↓ 2\.1k tokens\)$").unwrap().is_match(row)
}

fn last6(tag: &str, rows: &[String]) {
    println!("--- {tag} 最後 6 列 ---\n{}", rows[rows.len() - 6..].join("\n"));
}

fn long_reply_with_tool() -> serde_json::Value {
    let long: Vec<String> = (1..=60).map(|i| format!("LONG-{i}")).collect();
    serde_json::json!([
        { "type": "text", "text": long.join("\n") },
        { "type": "tool_use", "id": "t1", "name": "bash", "input": { "command": "echo TOOL_$((40+2))" } },
    ])
}

/// AC 1、4：閒置時固定在底部；縮放後以新寬度重繪，不留舊的分隔線，輸入中的字還在。
#[test]
fn ac1_ac4_idle_layout_and_resize() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    let rows = screen.wait_bar("閒置底部區", 120, "");
    last6("閒置 120x40", &rows);
    assert_eq!(rows.len(), 40);
    assert!(rows[38].contains("work") && rows[38].contains("moda") && rows[38].contains("ctx"), "{:?}", rows[38]);
    assert!(rows.iter().any(|l| l.contains("Welcome")), "歡迎畫面不可被蓋掉：\n{}", rows.join("\n"));

    screen.keys(&["-l", "draft"]);
    screen.wait_bar("輸入中", 120, "draft");
    screen.tmux(&["resize-window", "-x", "80", "-y", "24"]);
    let rows = screen.wait_bar("縮小後", 80, "draft");
    last6("縮放 80x24", &rows);
    assert_eq!(rows.len(), 24);
    assert!(!rows[..18].iter().any(|l| l.contains("──") && !l.contains('╭') && !l.contains('╰')), "殘留：\n{}", rows.join("\n"));
    screen.tmux(&["resize-window", "-x", "120", "-y", "40"]);
    screen.wait_bar("放大後", 120, "draft");
}

/// AC 2、3：工作中底部區不動、可輸入；結束後文字還在，按 Enter 送出。
#[test]
fn ac2_ac3_busy_layout_and_typing() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![long_reply_with_tool(), text("FINAL_ANSWER"), text("SECOND_ANSWER")], 1);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "--permission-mode acceptEdits --allowed-tools Bash");
    let mode = "  ⏵⏵ accept edits on (shift+tab to cycle)";
    let as_manual = |rows: &[String]| rows.iter().map(|l| l.replace(mode, MODE_LINE)).collect::<Vec<_>>();
    screen.wait("閒置", |r| bar_error(&as_manual(r), 120, "").is_none());
    screen.keys(&["go", "Enter"]);
    let rows = screen.wait("工具已執行且等待模型", |r| {
        r.iter().any(|l| l.contains("TOOL_42")) && r.iter().any(|l| l.contains("LONG-60")) && s.bodies.lock().unwrap().len() == 2
            && is_receiving(&as_manual(r)[34])
    });
    assert_bar(&as_manual(&rows), 120, "");
    assert!(is_receiving(&rows[34]), "進度列：{:?}", rows[34]);
    let elsewhere = |l: &String| l.contains("Thinking") || is_waiting(l) || is_receiving(l) || l == "assistant";
    assert!(!rows[..34].iter().any(elsewhere), "進度只在進度列、無角色標籤：\n{}", rows.join("\n"));
    last6("工作中", &rows);

    screen.keys(&["-l", "abx"]);
    screen.keys(&["BSpace"]);
    screen.keys(&["-l", "c"]);
    let rows = screen.wait("工作中輸入", |r| bar_error(&as_manual(r), 120, "abc").is_none());
    assert!(is_receiving(&rows[34]), "進度列：{:?}", rows[34]);
    last6("工作中輸入 abc", &rows);

    // 工作中縮放也要維持固定。
    screen.tmux(&["resize-window", "-x", "80", "-y", "24"]);
    screen.wait("工作中縮放", |r| r.len() == 24 && bar_error(&as_manual(r), 80, "abc").is_none());

    s.hold.store(false, Ordering::SeqCst);
    let rows = screen.wait("回合結束", |r| r.iter().any(|l| l.contains("● FINAL_ANSWER")) && r[18].is_empty());
    assert_bar(&as_manual(&rows), 80, "abc");
    screen.keys(&["Enter"]);
    let rows = screen.wait("第二回合", |r| r.iter().any(|l| l.contains("● SECOND_ANSWER")) && r[18].is_empty());
    assert_bar(&as_manual(&rows), 80, "");
    assert!(rows.iter().any(|l| l == "❯ abc"), "對話區應有使用者訊息：\n{}", rows.join("\n"));
    assert!(s.bodies.lock().unwrap().last().unwrap().contains("abc"));
    let history = screen.tmux(&["capture-pane", "-p", "-S", "-"]);
    assert!(!history.lines().any(|l| l.trim() == "assistant"), "不得有獨立的 assistant 列");
    assert!(history.contains("LONG-1\n"), "捲出畫面的輸出要留在終端捲動歷史");
}

/// AC 5：離開後捲動區域與 ECHO 已還原，shell 可用整個畫面。
#[test]
fn ac5_exit_restores_terminal() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    for leave in [&["/exit", "Enter"][..], &["C-d", "C-d"], &["C-c", "C-c"]] {
        let screen = Screen::start(tmux.clone(), s.port, serde_json::json!({}), "");
        screen.wait_bar("閒置", 120, "");
        for key in leave {
            screen.keys(&[key]);
            std::thread::sleep(Duration::from_millis(400));
        }
        screen.wait("回到 shell", |r| r.iter().filter(|l| l.starts_with("SH>")).count() >= 2);
        assert_eq!(screen.tmux(&["display-message", "-p", "#{scroll_region_upper} #{scroll_region_lower} #{cursor_flag}"]).trim(), "0 39 1");
        screen.keys(&["stty -a; seq 1 50; echo DONE", "Enter"]);
        let rows = screen.wait("shell 輸出", |r| r.iter().any(|l| l == "DONE"));
        assert_eq!(rows[38], "DONE", "{leave:?} 後 shell 應可捲到最後一列：\n{}", rows.join("\n"));
        let all = screen.tmux(&["capture-pane", "-p", "-S", "-"]);
        assert!(all.contains(" echo ") && all.contains(" icanon ") && !all.contains("-echo "), "{all}");
    }
}

/// 多行輸入：輸入列往上長高，其他列位置不變；刪掉後縮回。
#[test]
fn long_input_grows_upwards() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["-l", &"字".repeat(100)]);
    let rows = screen.wait("長高為兩列", |r| r[35].starts_with("❯ 字") && r[36].starts_with("  字"));
    assert_eq!((rows[34].as_str(), rows[37].as_str()), ("─".repeat(120).as_str(), "─".repeat(120).as_str()));
    assert_eq!(rows[39], MODE_LINE);
    // Ctrl+U 只刪一個畫面列（FR-335-03）；草稿兩列。
    screen.keys(&["C-u", "C-u"]);
    screen.wait_bar("縮回一列", 120, "");
}

/// 核准選單：打到一半的字不會被當成答案；清空草稿後才能回答。
#[test]
fn permission_prompt_keeps_draft() {
    let Some(tmux) = tmux_bin() else { return };
    let tool = serde_json::json!([{ "type": "tool_use", "id": "t1", "name": "bash", "input": { "command": "touch made_by_tool" } }]);
    let s = stub(vec![tool, text("AFTER_TOOL")], 0);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["go", "Enter"]);
    screen.wait("思考中", |r| is_waiting(&r[34]));
    screen.keys(&["-l", "draft"]);
    screen.wait_bar("草稿", 120, "draft");
    s.hold.store(false, Ordering::SeqCst);
    screen.wait("權限提示", |r| r.iter().any(|l| l.contains("1. Yes")));
    std::thread::sleep(Duration::from_millis(300)); // 真人看到提示後才按鍵
    screen.keys(&["1"]); // 有草稿時按鍵屬於草稿
    screen.wait("草稿", |r| r.iter().any(|l| l.trim_end() == "❯ draft1"));
    assert!(!screen._home.path().join("work/made_by_tool").exists(), "草稿不是答案");
    screen.keys(&["C-u"]);
    screen.wait("可以回答", |r| r.iter().any(|l| l.contains("❯ 1. Yes")));
    std::thread::sleep(Duration::from_millis(600));
    screen.keys(&["1"]);
    let rows = screen.wait("回合結束", |r| r.iter().any(|l| l.contains("AFTER_TOOL")) && r[34].is_empty());
    assert_bar(&rows, 120, "");
    assert!(!rows.iter().any(|l| l.contains("Please enter")), "{}", rows.join("\n"));
    assert!(screen._home.path().join("work/made_by_tool").exists(), "允許後工具應已執行");
}

/// 權限提示中被 Ctrl+C 中斷：草稿放回輸入列；下一輪工作中的進度、鍵入文字與縮放照常，輸入不被殘留的讀取吃掉。
#[test]
fn interrupted_permission_prompt_keeps_bar_working() {
    let Some(tmux) = tmux_bin() else { return };
    let tool = serde_json::json!([{ "type": "tool_use", "id": "t1", "name": "bash", "input": { "command": "touch made_by_tool" } }]);
    let s = stub(vec![tool, text("NEXT_ANSWER")], 0);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["go", "Enter"]);
    screen.wait("思考中", |r| is_waiting(&r[34]));
    screen.keys(&["-l", "draft"]);
    screen.wait_bar("草稿", 120, "draft");
    s.hold.store(false, Ordering::SeqCst);
    screen.wait("權限提示", |r| r.iter().any(|l| l.contains("1. Yes")));
    std::thread::sleep(Duration::from_millis(300));
    s.hold.store(true, Ordering::SeqCst);
    screen.keys(&["C-c"]);
    screen.wait("中斷訊息", |r| r.iter().any(|l| l.contains("Interrupted")));
    let rows = screen.wait_bar("中斷後草稿放回", 120, "draft");
    last6("權限提示中斷後", &rows);

    screen.keys(&["-l", "+two"]);
    screen.wait_bar("中斷後輸入", 120, "draft+two");
    screen.keys(&["Enter"]);
    screen.wait("下一輪進度列", |r| is_waiting(&r[34]));
    screen.keys(&["-l", "abc"]);
    let rows = screen.wait_bar("下一輪鍵入", 120, "abc");
    assert!(is_waiting(&rows[34]), "進度列：{:?}", rows[34]);
    screen.tmux(&["resize-window", "-x", "80", "-y", "24"]);
    screen.wait("下一輪縮放", |r| r.len() == 24 && bar_error(r, 80, "abc").is_none());
    s.hold.store(false, Ordering::SeqCst);
    let rows = screen.wait("回答", |r| r.iter().any(|l| l.contains("NEXT_ANSWER")) && r[18].is_empty());
    assert_bar(&rows, 80, "abc");
    assert!(s.bodies.lock().unwrap().last().unwrap().contains("draft+two"));
    assert!(!screen._home.path().join("work/made_by_tool").exists(), "中斷的工具不可執行");
}

/// turn 中縮到放不下：鍵入的字立即可見；y/n 提示的答案可見，先前打的字不併入答案、也不遺失。
#[test]
fn shrink_during_turn_restores_echo() {
    let Some(tmux) = tmux_bin() else { return };
    let tool = serde_json::json!([{ "type": "tool_use", "id": "t1", "name": "bash", "input": { "command": "touch made_by_tool" } }]);
    let s = stub(vec![tool, text("AFTER_TOOL")], 0);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["go", "Enter"]);
    screen.wait("思考中", |r| is_waiting(&r[34]));
    screen.keys(&["-l", "dra"]);
    screen.wait_bar("草稿", 120, "dra");
    screen.tmux(&["resize-window", "-x", "60", "-y", "7"]);
    screen.wait("底部區已移除", |r| r.len() == 7 && !r.iter().any(|l| l.contains("⏵⏵")));
    screen.keys(&["-l", "ft"]);
    screen.wait("縮小後鍵入可見", |r| r.iter().any(|l| l.ends_with("draft")));
    s.hold.store(false, Ordering::SeqCst);
    screen.wait("權限提示", |r| r.iter().any(|l| l.ends_with("Allow this action? [y/n]:")));
    std::thread::sleep(Duration::from_millis(300));
    screen.keys(&["y"]);
    screen.wait("答案可見", |r| r.iter().any(|l| l.ends_with("[y/n]: y")));
    screen.keys(&["Enter"]);
    screen.wait("回答", |r| r.iter().any(|l| l.contains("AFTER_TOOL")));
    assert!(screen._home.path().join("work/made_by_tool").exists(), "答案應為 y，工具應已執行");
    screen.tmux(&["resize-window", "-x", "120", "-y", "40"]);
    screen.wait("放大後草稿還在", |r| last_bar_ok(r, "draft"));
}

/// 自訂 statusLine 顯示在狀態列（REQ-076 互補），更新時不移動輸入列。
#[test]
fn custom_status_line_uses_status_row() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let cfg = serde_json::json!({ "statusLine": { "type": "command", "command": "echo CUSTOM-STATUS", "refreshInterval": 1 } });
    let screen = Screen::start(tmux, s.port, cfg, "");
    screen.wait("自訂狀態列", |r| r[38] == "CUSTOM-STATUS" && bar_error(r, 120, "").is_none());
    screen.keys(&["-l", "hey"]);
    std::thread::sleep(Duration::from_millis(1500));
    let rows = screen.wait_bar("更新後", 120, "hey");
    assert_eq!(rows[38], "CUSTOM-STATUS");
}

/// Ctrl+Z 停下時 shell 可用整個畫面，`fg` 後底部區與打到一半的字恢復；輸入有內容時第一次 Ctrl+C
/// 只清空輸入、不提示（AC-285-06），空輸入時再按一次才提示。
#[test]
fn suspend_resume_and_single_ctrl_c() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["-l", "draft"]);
    screen.wait_bar("草稿", 120, "draft");
    screen.keys(&["C-z"]);
    screen.wait("停下後的 shell", |r| r.iter().filter(|l| l.starts_with("SH>")).count() >= 2);
    let region = "#{scroll_region_upper} #{scroll_region_lower}";
    assert_eq!(screen.tmux(&["display-message", "-p", region]).trim(), "0 39");
    screen.keys(&["fg", "Enter"]);
    screen.wait_bar("fg 後", 120, "draft");
    screen.keys(&["C-c"]);
    screen.wait_bar("Ctrl+C 清空輸入", 120, "");
    let rows = screen.tmux(&["capture-pane", "-p"]);
    assert!(!rows.contains("Press Ctrl-C again to exit"), "有內容時第一次 Ctrl+C 不應提示");
    screen.keys(&["C-c"]);
    let rows = screen.wait("Ctrl+C 提示", |r| r.iter().any(|l| l == "Press Ctrl-C again to exit"));
    assert!(!rows[36].contains("^C"), "{:?}", rows[36]);
    screen.wait_bar("提示後", 120, "");
}

/// SIGTERM 也要還原終端。
#[test]
fn sigterm_restores_terminal() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "& echo pid=$! >pid; fg");
    screen.wait_bar("閒置", 120, "");
    let pid = std::fs::read_to_string(screen._home.path().join("work/pid")).unwrap();
    let pid: i32 = pid.trim().trim_start_matches("pid=").parse().unwrap();
    unsafe { libc::kill(pid, libc::SIGTERM) };
    screen.wait("回到 shell", |r| r.iter().filter(|l| l.starts_with("SH>")).count() >= 2);
    assert_eq!(screen.tmux(&["display-message", "-p", "#{scroll_region_lower}"]).trim(), "39");
    screen.keys(&["stty -a", "Enter"]);
    screen.wait("ECHO 已還原", |r| r.iter().any(|l| l.contains(" echo ")));
}

/// 終端縮到放不下時退回逐行輸出、輸入不遺失；放大後恢復固定。
#[test]
fn tiny_terminal_falls_back() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("TINY_ANSWER")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["-l", "keep"]);
    screen.wait_bar("輸入", 120, "keep");
    screen.tmux(&["resize-window", "-x", "60", "-y", "7"]);
    screen.wait("逐行提示符", |r| r.len() == 7 && r.iter().any(|l| l == "❯ keep"));
    screen.keys(&["-l", "it"]);
    screen.wait("逐行輸入", |r| r.iter().any(|l| l == "❯ keepit"));
    screen.tmux(&["resize-window", "-x", "120", "-y", "40"]);
    screen.wait("放大後恢復固定", |r| last_bar_ok(r, "keepit"));
    screen.keys(&["-l", "+me"]);
    screen.keys(&["Enter"]);
    screen.wait("回答", |r| r.iter().any(|l| l.contains("TINY_ANSWER")));
    screen.wait("送出後", |r| last_bar_ok(r, ""));
    assert!(s.bodies.lock().unwrap()[0].contains("keepit+me"));
}

/// bracketed paste 留在輸入列等 Enter；長貼上折疊，送出時還原全文、只送一次。
#[test]
fn paste_waits_for_enter_and_submits_once() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("PASTE_ANSWER")], usize::MAX);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.tmux(&["set-buffer", "p1\np2\np3\np4\np5"]);
    screen.keys(&["-l", "see "]);
    screen.tmux(&["paste-buffer", "-p"]);
    screen.wait_bar("折疊貼上", 120, "see [Pasted text #1 +5 lines]");
    assert!(s.bodies.lock().unwrap().is_empty(), "Enter 之前不可送出");
    screen.keys(&["Enter"]);
    let rows = screen.wait("回答", |r| r.iter().any(|l| l.contains("PASTE_ANSWER")));
    assert!(rows.iter().any(|l| l == "❯ see [Pasted text #1 +5 lines]"), "{}", rows.join("\n"));
    screen.wait_bar("送出後", 120, "");
    let bodies = s.bodies.lock().unwrap();
    assert!(bodies.len() == 1 && bodies[0].contains("see p1\\np2\\np3\\np4\\np5"), "{bodies:?}");
}

/// 每次模型請求中最後一則使用者訊息的文字。
fn prompts(s: &Stub) -> Vec<String> {
    let last_user = |req: &String| {
        let body: serde_json::Value = serde_json::from_str(req.split_once("\r\n\r\n").unwrap().1).unwrap();
        let content = &body["messages"].as_array().unwrap().iter().rfind(|m| m["role"] == "user").unwrap()["content"];
        match content.as_array() {
            Some(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("|"),
            None => content.as_str().unwrap().to_string(),
        }
    };
    s.bodies.lock().unwrap().iter().map(last_user).collect()
}

fn wait_prompts(screen: &Screen, s: &Stub, expected: &[&str]) {
    let idle = |r: &[String]| bar_error(r, 120, "").is_none() && r[34].is_empty();
    let start = Instant::now();
    while start.elapsed() < WAIT && !(prompts(s).len() >= expected.len() && idle(&screen.rows())) {
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(500)); // 多送的請求也要抓到
    let got = prompts(s);
    let same = got.len() == expected.len() && got.iter().zip(expected).all(|(g, e)| g.trim() == *e);
    assert!(same, "送出的訊息 {got:?}，預期 {expected:?}；畫面：\n{}", screen.rows().join("\n"));
}

/// FR-154-04：啟動前預打的多行逐行、同序提交（含兩行相同）；之後閒置時一次到達的多行仍是一次提交。
#[test]
fn pretyped_lines_submit_one_by_one() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let screen = Screen::launch(tmux, s.port, serde_json::json!({}), &format!("sleep 1; {BIN} --interactive"));
    screen.burst("same-q\nsame-q\nother-q\n");
    wait_prompts(&screen, &s, &["same-q", "same-q", "other-q"]);
    screen.burst("m1\nm2\n");
    wait_prompts(&screen, &s, &["same-q", "same-q", "other-q", "m1\nm2"]);
}

/// 同 `ac154_multi_line_pretype_in_order`，但終端有大小（使用固定底部區）。
#[test]
fn pretyped_questions_then_exit() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("5")], usize::MAX);
    let screen = Screen::launch(tmux, s.port, serde_json::json!({}), &format!("sleep 1; {BIN} --interactive"));
    screen.burst("2+3=?\n2+3=?\n/exit\n");
    screen.wait("回到 shell", |r| r.iter().filter(|l| l.starts_with("SH>")).count() >= 2);
    assert_eq!(prompts(&s), ["2+3=?", "2+3=?"]);
}

/// 預打一行後接一次 Ctrl+D：該行照常送出，預先輸入的 Ctrl+D 算一次，只提示不結束；
/// 800 ms 內再按一次才結束（REQ-285 AC-285-07）。
#[test]
fn pretyped_ctrl_d_still_exits() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], usize::MAX);
    let screen = Screen::launch(tmux, s.port, serde_json::json!({}), &format!("sleep 1; {BIN} --interactive"));
    screen.keys(&["only-q", "Enter", "C-d"]);
    screen.wait("Ctrl+D 提示", |r| r.iter().any(|l| l == "Press Ctrl-D again to exit"));
    screen.keys(&["C-d"]);
    screen.wait("回到 shell", |r| r.iter().filter(|l| l.starts_with("SH>")).count() >= 2);
    assert_eq!(prompts(&s), ["only-q"]);
}

/// turn 期間一次到達的多行：視為一則（與閒置時相同），排隊到結束後送出一次（D-198）。
#[test]
fn burst_during_turn_is_queued_as_one_message() {
    let Some(tmux) = tmux_bin() else { return };
    let s = stub(vec![text("ok")], 0);
    let screen = Screen::start(tmux, s.port, serde_json::json!({}), "");
    screen.wait_bar("閒置", 120, "");
    screen.keys(&["go", "Enter"]);
    screen.wait("思考中", |r| is_waiting(&r[34]));
    screen.burst("t-same\nt-same\nt-other\n");
    let queued = ["❯ t-same", "  t-same", "  t-other", "  ⎿  Queued"];
    screen.wait("排隊區", |r| r.windows(4).any(|w| w == queued));
    s.hold.store(false, Ordering::SeqCst);
    wait_prompts(&screen, &s, &["go", "t-same\nt-same\nt-other"]);
}
