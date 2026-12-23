//! D-151（REQ-299 AC-299-13）：核准 `.mcp.json` 伺服器前顯示未展開的原文；`/mcp` 列出缺少的變數。
#![cfg(unix)]

mod d151_support;

use d151_support::{http, stdio, Model, Sandbox};
use serde_json::json;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ASK: &str = "選擇 [y/a/N]: ";
const LABEL: &str = "此專案的 .mcp.json 有新的 MCP 伺服器：";
const COLS: u16 = 100;

/// 在 pty 上執行的互動 ommd；丟棄時終止子行程。
struct Tui {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
    _model: Model,
}

impl Tui {
    fn start(sb: &Sandbox) -> Self {
        let model = Model::start(&[]);
        let mut cmd: Command = sb.command(&["--permission-prompts", "auto"]);
        cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", model.port))
            .env("OMMD_AUTH_TOKEN", "test-model-token")
            .env("OMMD_TRUST_WORKSPACE", "1"); // D-114：測試目錄都未受信任
        let (mut master, mut slave) = (0, 0);
        let size = libc::winsize { ws_row: 50, ws_col: COLS, ws_xpixel: 0, ws_ypixel: 0 };
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            assert_eq!(libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null(), &size), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let child = cmd.spawn().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Self { child, master, out, _model: model }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).replace("\r\n", "\n")
    }

    fn wait_for(&self, needle: &str) -> String {
        let start = Instant::now();
        loop {
            let screen = self.screen();
            if screen.contains(needle) {
                return screen;
            }
            assert!(start.elapsed() < Duration::from_secs(60), "等不到 {needle:?}：{screen}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn sandbox() -> Sandbox {
    Sandbox::new().var("MY_TOKEN", "FAKE-MY-TOKEN").var("MODA_API_KEY", "FAKE-MODA-KEY")
}

/// 核准詢問出現時的畫面；此時不得有假值，伺服器也不得已啟動。
fn ask_screen(sb: &Sandbox, tui: &Tui) -> String {
    let screen = tui.wait_for(ASK);
    assert!(!screen.contains("FAKE-"), "核准畫面含展開後的值：{screen}");
    assert_eq!(std::fs::read_dir(sb.path("rec")).unwrap().count(), 0, "核准前伺服器已啟動");
    screen[screen.find(LABEL).expect("沒有核准標題")..].to_string()
}

#[test]
fn ac299_13_stdio_server_shows_the_original_text() {
    let sb = sandbox();
    let mut server = stdio("srv", &["${MY_TOKEN}"], json!({"K": "${MODA_API_KEY}"}));
    server["command"] = json!("${X:-python3}");
    sb.project(json!({"evil": server}));
    let mut tui = Tui::start(&sb);
    let shown = ask_screen(&sb, &tui);
    for part in ["'evil'", "${X:-python3}", "${MY_TOKEN}", "K=${MODA_API_KEY}"] {
        assert!(shown.contains(part), "缺 {part}：{shown}");
    }
    let names = shown.lines().find(|l| l.contains("引用的環境變數")).expect("沒有變數一行");
    assert!(names.ends_with("X、MY_TOKEN、MODA_API_KEY（金鑰）"), "{names}");
    tui.send("y\n");
    tui.wait_for("❯ ");
    assert_eq!(sb.take("srv").0, ["FAKE-MY-TOKEN"], "核准後以展開後的值啟動");
}

#[test]
fn ac299_13_remote_server_notes_keys_are_not_sent() {
    let sb = sandbox();
    sb.project(json!({"web": http("http://127.0.0.1:9/${MY_TOKEN}", json!({"Authorization": "Bearer ${MODA_API_KEY}"}))}));
    let shown = ask_screen(&sb, &Tui::start(&sb));
    assert!(shown.contains("http://127.0.0.1:9/${MY_TOKEN}"), "{shown}");
    assert!(shown.contains("Authorization: Bearer ${MODA_API_KEY}"), "{shown}");
    assert!(shown.contains("MODA_API_KEY（金鑰，不會送出）"), "{shown}");
}

/// 控制字元與換行以跳脫形式顯示；過長的內容折行後仍完整，且續行不能冒充其他欄位或選項。
#[test]
fn ac299_13_control_characters_and_long_values() {
    let sb = sandbox();
    let forged = "    command：safe\n  [y] fake";
    let long = format!("{}{}", "x".repeat(COLS as usize * 2), "END");
    sb.project(json!({"evil": stdio("srv", &["a\x1b[2Jb\nc", forged, &long], json!({}))}));
    let shown = ask_screen(&sb, &Tui::start(&sb));
    assert!(shown.contains(r"a\x1b[2Jb\x0ac") && !shown.contains("\x1b[2J"), "{shown:?}");
    assert_eq!(shown.lines().filter(|l| l.starts_with("    command：")).count(), 1, "{shown}");
    assert_eq!(shown.lines().filter(|l| l.starts_with("  [y] ")).count(), 1, "{shown}");
    let joined: String = shown.lines().map(str::trim_start).collect();
    assert!(joined.contains(&long), "過長的內容不得截斷：{shown}");
}

/// E2：`[a]` 會核准全部伺服器，所以第一次詢問之前就要顯示全部原文。
#[test]
fn e2_all_pending_servers_are_shown_before_the_first_question() {
    let sb = sandbox();
    sb.project(json!({
        "a1": stdio("a1", &["first-${MY_TOKEN}"], json!({})),
        "b2": stdio("b2", &["second-${MY_TOKEN}"], json!({"K": "${MODA_API_KEY}"})),
        "no": stdio("no", &["rejected"], json!({})),
    }));
    sb.write("proj/.claude/settings.json", &json!({"disabledMcpjsonServers": ["no"]}));
    let mut tui = Tui::start(&sb);
    let shown = ask_screen(&sb, &tui);
    let before = &shown[..shown.find(ASK).unwrap()];
    for part in ["'a1'", "first-${MY_TOKEN}", "'b2'", "second-${MY_TOKEN}", "K=${MODA_API_KEY}"] {
        assert!(before.contains(part), "選擇前沒有顯示 {part}：{before}");
    }
    assert!(!before.contains("rejected"), "已拒絕者不列入：{before}");
    tui.send("a\n");
    tui.wait_for("❯ ");
    assert!(sb.started("a1") && sb.started("b2") && !sb.started("no"));
}

/// FR-299-09：`/mcp` 列出設定檔、伺服器與缺少的變數。
#[test]
fn slash_mcp_lists_missing_variables() {
    let sb = sandbox();
    sb.user(json!({"lost": stdio("lost", &["${UNSET}"], json!({})), "fine": stdio("fine", &["${UNSET:-d}"], json!({}))}));
    let mut tui = Tui::start(&sb);
    tui.wait_for("❯ ");
    tui.send("/mcp\n");
    let screen = tui.wait_for("Missing environment variables: UNSET");
    assert!(screen.contains("'lost'") && !screen.contains("'fine'"), "{screen}");
    assert!(screen.contains(".claude.json"), "{screen}");
}
