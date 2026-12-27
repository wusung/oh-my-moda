//! D-195（REQ-207 FR-207-15／AC-207-16）：會話名稱在上分隔線右端，輸入列只有 `❯ `。
//!
//! 以 tmux 的「畫面內容」判定；每個測試用獨立的 tmux server 與隔離 HOME，模型是 127.0.0.1 stub。
//! 沒有 tmux 時印出略過原因。
#![cfg(unix)]

use console::measure_text_width;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const WAIT: Duration = Duration::from_secs(30);

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= end + 4 + len.unwrap_or(0usize) {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

/// 模型 stub：`hold` 為真時扣住回覆（最多 60 秒），之後回 `STUB-ANSWER`。
fn stub(hold: &Arc<AtomicBool>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hold = Arc::clone(hold);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let hold = Arc::clone(&hold);
            std::thread::spawn(move || {
                let post = read_request(&mut stream).starts_with("POST");
                let start = Instant::now();
                while post && hold.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(60) {
                    std::thread::sleep(Duration::from_millis(20));
                }
                let body = serde_json::json!({
                    "id": "msg", "type": "message", "role": "assistant", "model": "moda",
                    "content": [{ "type": "text", "text": "STUB-ANSWER" }], "stop_reason": "end_turn",
                    "usage": { "input_tokens": 10, "output_tokens": 10 },
                });
                let (status, body) = if post { ("200 OK", body.to_string()) } else { ("404 Not Found", "{}".into()) };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            });
        }
    });
    port
}

/// 一個 tmux 視窗（預設 100x40）：先開 shell，再於其中執行 ommd。
struct Screen {
    tmux: PathBuf,
    socket: String,
    hold: Arc<AtomicBool>,
    _home: tempfile::TempDir,
}

impl Screen {
    /// 沒有 tmux 時回傳 `None`。
    fn start(args: &str) -> Option<Self> {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let found = std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join("tmux")).find(|p| p.is_file());
        let Some(tmux) = found else {
            eprintln!("SKIP d195_name_on_divider：PATH 內沒有 tmux，無法擷取畫面");
            return None;
        };
        let hold = Arc::new(AtomicBool::new(false));
        let port = stub(&hold);
        let home = tempfile::tempdir().unwrap();
        let work = home.path().join("work");
        std::fs::create_dir_all(&work).unwrap();
        let conf = home.path().join("tmux.conf");
        std::fs::write(&conf, "set -g status off\nset -g escape-time 0\n").unwrap();
        let shell = format!(
            "timeout --foreground 120 env -i PATH=\"$PATH\" HOME='{h}' TERM=screen LC_ALL=C.UTF-8 PS1='SH> ' OMMD_SESSIONS_DIR='{h}/sessions' \
             OMMD_BASE_URL=http://127.0.0.1:{port} OMMD_AUTH_TOKEN=test-fake-token OMMD_MODEL=moda OMMD_TRUST_WORKSPACE=1 sh",
            h = home.path().display()
        );
        let socket = format!("d195-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst));
        let screen = Screen { tmux, socket, hold, _home: home };
        let (conf, work) = (conf.to_str().unwrap(), work.to_str().unwrap());
        screen.tmux(&["-u", "-f", conf, "new-session", "-d", "-x", "100", "-y", "40", "-c", work, &shell]);
        screen.wait("shell", |s| s.iter().any(|l| l.starts_with("SH>")));
        screen.run(args);
        Some(screen)
    }

    /// 在 shell 執行 ommd；先清畫面，讓指令列不留在畫面上。
    fn run(&self, args: &str) {
        self.line(&format!("clear; {BIN} --interactive {args}"));
    }

    fn tmux(&self, args: &[&str]) -> String {
        let out = Command::new(&self.tmux).args(["-L", &self.socket]).args(args).env_remove("TMUX").output().unwrap();
        assert!(out.status.success(), "tmux {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn typed(&self, text: &str) {
        self.tmux(&["send-keys", "-l", text]);
    }

    fn line(&self, text: &str) {
        self.typed(text);
        self.tmux(&["send-keys", "Enter"]);
    }

    fn resize(&self, cols: usize, rows: usize) {
        self.tmux(&["resize-window", "-x", &cols.to_string(), "-y", &rows.to_string()]);
    }

    fn title(&self) -> String {
        self.tmux(&["display-message", "-p", "#{pane_title}"]).trim().to_string()
    }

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

    /// 等到底部區正好是：上分隔線＝`top`、輸入列＝`input`、下分隔線整列 `─`。
    fn wait_bar(&self, what: &str, top: &str, input: &[&str]) -> Vec<String> {
        let start = Instant::now();
        loop {
            let rows = self.rows();
            let Some(error) = bar_error(&rows, top, input) else { return rows };
            assert!(start.elapsed() < WAIT, "{what}：{error}，畫面：\n{}", rows.join("\n"));
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// 以 `/resume` 選單選取摘要含 `label` 的會話。
    fn resume(&self, label: &str) {
        self.line("/resume");
        let is_row = |l: &&String| l.trim_start().starts_with('[') && l.contains(label);
        let rows = self.wait("會話選單", |r| r.iter().any(|l| l.contains("Enter number")) && r.iter().any(|l| is_row(&l)));
        let row = rows.iter().rfind(is_row).unwrap();
        self.line(row.trim_start().trim_start_matches('[').split(']').next().unwrap());
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = Command::new(&self.tmux).args(["-L", &self.socket, "kill-server"]).output();
    }
}

fn full(cols: usize) -> String {
    "─".repeat(cols)
}

/// 預期的上分隔線：`────… <名稱> ─`。
fn named(name: &str, cols: usize) -> String {
    format!("{} {name} ─", "─".repeat(cols - measure_text_width(name) - 3))
}

/// 由下往上比對模式列、狀態列、下分隔線、輸入列、上分隔線；其上不得殘留分隔線。
fn bar_error(rows: &[String], top: &str, input: &[&str]) -> Option<String> {
    let at = rows.len().checked_sub(input.len() + 5)?;
    let (above, bar) = rows.split_at(at);
    let cols = measure_text_width(top);
    if bar[1] != top {
        return Some(format!("上分隔線不符：{:?}，預期 {top:?}", bar[1]));
    }
    for (i, text) in input.iter().enumerate() {
        let expected = format!("{}{text}", if i == 0 { "❯ " } else { "  " });
        if bar[2 + i] != expected.trim_end() {
            return Some(format!("輸入列不符：{:?}，預期 {expected:?}", bar[2 + i]));
        }
    }
    if bar[2 + input.len()] != full(cols) {
        return Some(format!("下分隔線不符：{:?}", bar[2 + input.len()]));
    }
    if !bar[4 + input.len()].contains("shift+tab to cycle") {
        return Some("末列不是模式列".into());
    }
    // 歡迎框的框線縮放後可能折成兩列，不算殘留。
    let left = |l: &String| (l.contains("──") && !l.contains(['╭', '╮', '╰', '╯'])) || l.ends_with(" ─") || l.contains("shift+tab");
    above.iter().find(|l| left(l)).map(|l| format!("底部區殘留在對話區：{l:?}"))
}

/// AC-207-16：100 欄的版面、縮到 60 欄、終端標題（AC-056-03）。
#[test]
fn name_sits_on_the_top_divider_and_follows_resize() {
    let name = "D-154-swe-ommd";
    let Some(s) = Screen::start(&format!("--name {name}")) else { return };
    let rows = s.wait_bar("100 欄", &named(name, 100), &[""]);
    assert!(!rows.iter().any(|l| l.contains("[D-154-swe-ommd]")), "{}", rows.join("\n"));
    println!("--- 100 欄最後 6 列 ---\n{}", rows[34..].join("\n"));
    assert_eq!(s.title(), name);
    s.resize(60, 40);
    s.wait_bar("60 欄", &named(name, 60), &[""]);
    s.resize(100, 40);
    s.wait_bar("放大回 100 欄", &named(name, 100), &[""]);
}

/// AC-207-16：沒有名稱時上、下分隔線都整列為 `─`。
#[test]
fn without_a_name_both_dividers_are_plain() {
    let Some(s) = Screen::start("") else { return };
    s.wait_bar("沒有名稱", &full(100), &[""]);
}

/// AC-207-16：中文名稱以顯示寬度計；兩行輸入時上分隔線不變，後續列縮排兩格。
#[test]
fn wide_name_and_two_line_input() {
    let Some(s) = Screen::start("--name 測試名稱") else { return };
    s.wait_bar("中文名稱", &named("測試名稱", 100), &[""]);
    s.tmux(&["set-buffer", "line1\nline2"]);
    s.tmux(&["paste-buffer", "-p"]);
    s.wait_bar("兩行輸入", &named("測試名稱", 100), &["line1", "line2"]);
}

/// AC-207-16：40 欄、名稱超過 37 欄時截斷，儲存的名稱不變。
#[test]
fn long_name_is_truncated_at_40_columns() {
    let name = "D-154-swe-ommd-very-long-session-name-that-goes-on";
    let Some(s) = Screen::start(&format!("--name {name}")) else { return };
    s.wait_bar("100 欄", &named(name, 100), &[""]);
    s.resize(40, 40);
    s.wait_bar("40 欄", " D-154-swe-ommd-very-long-session-nam… ─", &[""]);
    assert_eq!(s.title(), name);
}

/// 縮放時終端把跨欄界的全形字整個移到下一列，重排後多一列；不得留下舊的分隔線。
#[test]
fn halving_the_width_leaves_no_residue_with_a_wide_name() {
    let name = format!("{}x", "字".repeat(44));
    let Some(s) = Screen::start(&format!("--name {name}")) else { return };
    s.wait_bar("100 欄", &named(&name, 100), &[""]);
    s.resize(50, 40);
    s.wait_bar("50 欄", &format!(" {}… ─", "字".repeat(23)), &[""]);
}

/// AC-207-16：模型工作中，名稱位置與輸入列同閒置時；工作中縮放也重新計算。
#[test]
fn name_stays_while_the_model_is_working() {
    let Some(s) = Screen::start("--name work") else { return };
    s.wait_bar("閒置", &named("work", 100), &[""]);
    s.hold.store(true, Ordering::SeqCst);
    s.line("go");
    let working = |r: &[String]| r.len() == 40 && r[34].contains('…');
    s.wait("進度列", working);
    s.typed("draft");
    let rows = s.wait_bar("工作中", &named("work", 100), &["draft"]);
    assert!(working(&rows), "擷取時應仍在工作中：\n{}", rows.join("\n"));
    s.resize(60, 40);
    let rows = s.wait_bar("工作中縮放", &named("work", 60), &["draft"]);
    assert!(working(&rows), "擷取時應仍在工作中：\n{}", rows.join("\n"));
    s.hold.store(false, Ordering::SeqCst);
    s.wait("回答", |r| r.iter().any(|l| l.contains("STUB-ANSWER")) && r[34].is_empty());
    s.wait_bar("回合結束", &named("work", 60), &["draft"]);
}

/// AC-207-16：`/clear` 沿用名稱；`/clear done` 後沒有名稱；`/resume` 後顯示目標會話的名稱。
#[test]
fn clear_and_resume_update_the_name() {
    let Some(s) = Screen::start("--name work") else { return };
    s.wait_bar("啟動", &named("work", 100), &[""]);
    s.line("first");
    s.wait("回答", |r| r.iter().any(|l| l.contains("STUB-ANSWER")));
    s.line("/clear");
    s.wait("清除畫面", |r| !r.iter().any(|l| l.contains("STUB-ANSWER")));
    s.wait_bar("/clear", &named("work", 100), &[""]);
    s.line("second");
    s.wait("回答", |r| r.iter().any(|l| l.contains("STUB-ANSWER")));
    s.line("/clear done");
    s.wait_bar("/clear done", &full(100), &[""]);
    s.resume("done");
    s.wait_bar("/resume done", &named("done", 100), &[""]);
}

/// 啟動時以 `--resume` 接續具名會話（沒有給 `--name`），一樣顯示該會話的名稱。
#[test]
fn resuming_at_startup_shows_the_stored_name() {
    let Some(s) = Screen::start("--name 已存名稱") else { return };
    s.wait_bar("第一次啟動", &named("已存名稱", 100), &[""]);
    s.line("hello");
    s.wait("回答", |r| r.iter().any(|l| l.contains("STUB-ANSWER")));
    s.line("/exit");
    s.wait("回到 shell", |r| r.iter().any(|l| l.contains("Goodbye!")) && r.iter().any(|l| l == "SH>"));
    s.run("--resume 已存名稱");
    s.wait_bar("--resume", &named("已存名稱", 100), &[""]);
}

/// 名稱含控制序列與換行：上分隔線仍是一列，畫面沒有被清除。
#[test]
fn control_characters_in_the_name_do_not_break_the_screen() {
    let Some(s) = Screen::start(r#"--name "$(printf 'ev\033[2Jil\nna\rme')""#) else { return };
    let rows = s.wait_bar("控制字元", &named("evilname", 100), &[""]);
    assert!(rows.iter().any(|l| l.contains("Welcome")), "歡迎畫面不可被清除：\n{}", rows.join("\n"));
    s.typed("x");
    let rows = s.wait_bar("重畫後", &named("evilname", 100), &["x"]);
    assert!(rows.iter().any(|l| l.contains("Welcome")), "歡迎畫面不可被清除：\n{}", rows.join("\n"));
}

/// 終端太小、不使用底部區時，提示符只有 `❯ `，不顯示名稱；放大後恢復。
#[test]
fn small_terminal_prompt_has_no_name() {
    let Some(s) = Screen::start("--name work") else { return };
    s.wait_bar("閒置", &named("work", 100), &[""]);
    s.typed("keep");
    s.wait_bar("輸入", &named("work", 100), &["keep"]);
    s.resize(60, 7);
    // tmux 先重排舊畫面，ommd 之後才重畫：等到提示符上方是逐行模式的 60 欄分隔線。
    let redrawn = |r: &[String]| r.windows(2).any(|w| w[0] == full(60) && w[1] == "❯ keep");
    let rows = s.wait("逐行提示符", |r| r.len() == 7 && redrawn(r));
    assert!(!rows.iter().any(|l| l.contains("work ─") || l.contains("[work]")), "{}", rows.join("\n"));
    s.resize(100, 40);
    // 逐行輸出留在對話區的舊分隔線不算殘留，只看最後 6 列。
    s.wait("放大後恢復", |r| r.len() == 40 && bar_error(&r[34..], &named("work", 100), &["keep"]).is_none());
}
