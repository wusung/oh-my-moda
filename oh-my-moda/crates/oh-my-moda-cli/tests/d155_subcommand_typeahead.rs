//! D-155：獨立子命令的確認詢問只採用詢問出現之後輸入的內容。
//!
//! 在 PTY 上執行 ommd。`purge` 會刪資料並改寫 `$HOME/.claude.json`，因此一律經
//! [`Sandbox::command`] 建立命令：環境清空、HOME 與 XDG 目錄都在暫存目錄，不成立就 panic、不執行。
#![cfg(target_os = "linux")]

#[path = "common/signals.rs"]
mod signals;

use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一等待條件的上限（到時即失敗，不作為同步手段）。
const STEP: Duration = Duration::from_secs(30);
/// 詢問出現後不輸入，觀察這段時間內沒有自行往下走。
const HOLD: Duration = Duration::from_millis(200);

/// 一個子命令與它依序出現的詢問。
struct Case {
    args: &'static [&'static str],
    asks: &'static [&'static str],
    /// 同意每個詢問的輸入。
    accept: &'static [&'static str],
    /// 拒絕時依序的輸入；拒絕後不再詢問的不列。
    refuse: &'static [&'static str],
    refuse_code: i32,
    /// 同意後動作是否已執行。
    applied: fn(&Sandbox) -> bool,
}

const ULTRAREVIEW: Case = Case {
    args: &["ultrareview"],
    asks: &["ultrareview sends its changes to the moda model. [y/N] "],
    accept: &["y\r"],
    refuse: &["n\r"],
    refuse_code: 1,
    applied: |sb| {
        let trusted = fs::read_to_string(sb.path(TRUST)).unwrap_or_default();
        trusted.trim() == sb.path("proj").to_str().unwrap() && sb.requests() > 0
    },
};
const PURGE: Case = Case {
    args: &["purge"],
    asks: &["Proceed? [y/N] "],
    accept: &["y\r"],
    refuse: &["n\r"],
    refuse_code: 0,
    applied: purged,
};
const PURGE_ALL: Case = Case { args: &["purge", "--all"], ..PURGE };
const PURGE_EACH: Case = Case {
    args: &["purge", "-i"],
    asks: &["(transcripts)? [y/N] ", "(tasks)? [y/N] ", "(~/.claude.json entry)? [y/N] "],
    accept: &["y\r", "y\r", "y\r"],
    refuse: &["n\r", "n\r", "n\r"],
    ..PURGE
};
const PURGE_ALL_EACH: Case = Case {
    args: &["purge", "--all", "-i"],
    asks: &["Delete transcripts for ", "Delete tasks for ", "Delete ~/.claude.json entry for "],
    ..PURGE_EACH
};
const IMPORT: Case = Case {
    args: &["import", "codex"],
    asks: &["確定要匯入嗎？[y/N]: "],
    accept: &["y\r"],
    refuse: &["n\r"],
    refuse_code: 0,
    applied: |sb| sb.settings()["model"] == "gpt-5",
};
const IMPORT_PICK: Case = Case {
    args: &["import"],
    asks: &["請選擇來源 [1-1] 或輸入名稱: ", "確定要匯入嗎？[y/N]: "],
    accept: &["1\r", "y\r"],
    refuse: &["\r"],
    ..IMPORT
};
const RESET: Case = Case {
    args: &["auto-mode", "reset"],
    asks: &["繼續嗎？[y/N] "],
    accept: &["y\r"],
    refuse: &["n\r"],
    refuse_code: 0,
    applied: |sb| sb.settings().get("autoMode").is_none(),
};

const TRUST: &str = "home/.config/ommd/trusted-folders";
const SETTINGS: &str = "home/.ommd/settings.json";
const REGISTRY: &str = "home/.claude.json";

fn purged(sb: &Sandbox) -> bool {
    let registry: Value = serde_json::from_str(&sb.read(REGISTRY)).unwrap();
    !sb.data("transcripts").exists() && !sb.data("tasks").exists() && registry["projects"] == json!({})
}

struct Sandbox {
    root: tempfile::TempDir,
    port: u16,
    requests: Arc<AtomicUsize>,
    /// 執行前的 (登錄檔, 設定檔) 內容。
    before: (String, String),
}

impl Sandbox {
    fn new(case: &Case) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d155-").tempdir().unwrap();
        let (port, requests) = stub();
        let mut sb = Self { root, port, requests, before: Default::default() };
        for dir in ["proj", "bin", "home/.ommd", "home/.codex"] {
            fs::create_dir_all(sb.path(dir)).unwrap();
        }
        for kind in ["transcripts", "tasks"] {
            fs::create_dir_all(sb.data(kind)).unwrap();
            fs::write(sb.data(kind).join("keep"), "x").unwrap();
        }
        let registry = json!({"projects": {sb.path("proj").to_str().unwrap(): {}}});
        fs::write(sb.path(REGISTRY), registry.to_string()).unwrap();
        fs::write(sb.path(SETTINGS), json!({"autoMode": {}, "theme": "dark"}).to_string()).unwrap();
        fs::write(sb.path("home/.codex/config.toml"), "model = \"gpt-5\"\n").unwrap();
        fs::write(sb.path("managed.json"), "{}").unwrap();
        if case.args[0] == "ultrareview" {
            sb.init_repo();
        }
        sb.before = (sb.read(REGISTRY), sb.read(SETTINGS));
        sb
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(rel)
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.path(rel)).unwrap()
    }

    fn settings(&self) -> Value {
        serde_json::from_str(&self.read(SETTINGS)).unwrap()
    }

    /// `~/.claude/projects/<key>/<kind>`。
    fn data(&self, kind: &str) -> PathBuf {
        let key: String =
            self.path("proj").to_str().unwrap().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        self.path("home/.claude/projects").join(key).join(kind)
    }

    fn requests(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }

    /// main 一個 commit，feature 分支再一個。
    fn init_repo(&self) {
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(self.path("proj"))
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(args)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
        };
        git(&["init", "-q", "-b", "main"]);
        fs::write(self.path("proj/a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "a.rs"]);
        git(&["commit", "-qm", "base"]);
        git(&["checkout", "-qb", "feature"]);
        fs::write(self.path("proj/a.rs"), "fn a() { b() }\n").unwrap();
        git(&["commit", "-qam", "change"]);
    }

    fn command(&self, args: &[&str]) -> Command {
        // import 會以 PATH 偵測來源工具：除了需要 git 的 ultrareview，一律用空目錄。
        let path = match args[0] {
            "ultrareview" => std::env::var_os("PATH").unwrap(),
            _ => self.path("bin").into(),
        };
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", path)
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("home/.config"))
            .env("XDG_DATA_HOME", self.path("home/.local/share"))
            .env("XDG_STATE_HOME", self.path("home/.local/state"))
            .env("XDG_CACHE_HOME", self.path("home/.cache"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .args(args);
        assert_isolated(&cmd);
        cmd
    }

    /// 資料、登錄檔、設定檔都沒變，沒有信任紀錄，stub 沒有收到請求。
    fn assert_untouched(&self, what: &str) {
        self.assert_data_kept(what);
        assert_eq!((self.read(REGISTRY), self.read(SETTINGS)), self.before, "{what}：檔案不得改寫");
        assert!(!self.path(TRUST).exists(), "{what}：不得寫入信任檔");
        assert_eq!(self.requests(), 0, "{what}：不得送出請求");
    }

    fn assert_data_kept(&self, what: &str) {
        for kind in ["transcripts", "tasks"] {
            assert!(self.data(kind).join("keep").exists(), "{what}：{kind} 不得刪除");
        }
    }
}

/// 執行前的防護：HOME 必須是暫存目錄之下的既有目錄，且不是使用者真正的 HOME。
fn assert_isolated(cmd: &Command) {
    let home = cmd.get_envs().find(|(k, _)| *k == "HOME").and_then(|(_, v)| v).expect("必須設定 HOME");
    let home = PathBuf::from(home).canonicalize().unwrap();
    let tmp = std::env::temp_dir().canonicalize().unwrap();
    assert!(home.starts_with(&tmp) && home != tmp, "HOME 不在暫存目錄：{}", home.display());
    if let Some(real) = std::env::var_os("HOME").and_then(|h| PathBuf::from(h).canonicalize().ok()) {
        assert_ne!(home, real, "HOME 不得為使用者的 HOME");
    }
}

/// 模型 stub：計數 POST 請求，一律回空的審查結果。
fn stub() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(AtomicUsize::new(0));
    let count = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let count = count.clone();
            std::thread::spawn(move || serve(stream, &count));
        }
    });
    (port, requests)
}

fn serve(mut stream: TcpStream, count: &AtomicUsize) -> Option<()> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    let head = loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            break head;
        }
    };
    let (status, body) = if head.starts_with("post ") {
        count.fetch_add(1, Ordering::SeqCst);
        let reply = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub",
                           "content": [{"type": "text", "text": "[]"}], "stop_reason": "end_turn",
                           "usage": {"input_tokens": 1, "output_tokens": 1}});
        ("200 OK", reply.to_string())
    } else {
        ("404 Not Found", "{}".to_string())
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
    .ok()
}

/// 在 PTY 上執行的子命令。
struct Term {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

/// 開一對 PTY；兩端開啟時就帶 `O_CLOEXEC`，不會漏給其他測試執行緒的子行程。
fn open_pty() -> (File, File) {
    // SAFETY: 每個 fd 檢查後立即由 File 擁有；ptsname_r 只寫入 name。
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(master >= 0);
        let master = File::from_raw_fd(master);
        let fd = master.as_raw_fd();
        assert_eq!((libc::grantpt(fd), libc::unlockpt(fd)), (0, 0));
        let mut name = [0 as libc::c_char; 128];
        assert_eq!(libc::ptsname_r(fd, name.as_mut_ptr(), name.len()), 0);
        let slave = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(slave >= 0);
        (master, File::from_raw_fd(slave))
    }
}

impl Term {
    /// `early`：啟動前就已在終端裡的輸入。
    fn spawn(mut cmd: Command, early: &str) -> Self {
        let (mut master, slave) = open_pty();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), out.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        if !early.is_empty() {
            master.write_all(early.as_bytes()).unwrap();
            // 每個 Enter 都回顯＝全部已進入終端的輸入緩衝。
            let lines = early.matches('\r').count();
            let echoed = || out.lock().unwrap().iter().filter(|b| **b == b'\n').count() >= lines;
            wait_until("先輸入的字回顯", echoed, String::new);
        }
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                signals::restore_defaults()
            });
        }
        Self { child: cmd.spawn().unwrap(), master, out }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn wait_for(&self, needle: &str) {
        wait_until(&format!("{needle:?}"), || self.screen().contains(needle), || self.screen());
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 詢問已出現且不再輸入：行程持續等待。
    fn assert_waiting(&mut self, what: &str) {
        let start = Instant::now();
        while start.elapsed() < HOLD {
            let status = self.child.try_wait().unwrap();
            assert!(status.is_none(), "{what}：應停在詢問，卻已結束（{status:?}）；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn wait_exit(&mut self) -> ExitStatus {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(start.elapsed() < STEP, "行程沒有結束；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// 終端的行規旗標（主控端讀到的就是從端的設定）。
    fn local_flags(&self) -> libc::tcflag_t {
        // SAFETY: termios 為純資料結構，tcgetattr 只寫入該結構。
        unsafe {
            let mut term: libc::termios = std::mem::zeroed();
            assert_eq!(libc::tcgetattr(self.master.as_raw_fd(), &mut term), 0);
            term.c_lflag
        }
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            // SAFETY: 尚未回收，pid 仍屬於這個子行程；它是自己行程群組的首領（setsid）。
            unsafe { libc::kill(-(self.child.id() as libc::pid_t), libc::SIGKILL) };
        }
        let _ = self.child.wait();
    }
}

fn wait_until(what: &str, ok: impl Fn() -> bool, screen: impl Fn() -> String) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < STEP, "等不到{what}；畫面：\n{}", screen());
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// 依序等每個詢問出現再輸入對應的回答，回傳結束碼。
fn answer(term: &mut Term, asks: &[&str], answers: &[&str]) -> Option<i32> {
    for (ask, keys) in asks.iter().zip(answers) {
        term.wait_for(ask);
        term.send(keys);
    }
    term.wait_exit().code()
}

/// 詢問出現前輸入 `typed`：停在第一個詢問、什麼都沒做；之後拒絕，仍然什麼都沒做。
fn ignores_typed_ahead(case: &Case, typed: &[&str]) {
    for early in typed {
        let what = format!("{:?} 先輸入 {early:?}", case.args);
        let sb = Sandbox::new(case);
        let mut term = Term::spawn(sb.command(case.args), early);
        term.wait_for(case.asks[0]);
        term.assert_waiting(&what);
        sb.assert_untouched(&what);
        let code = answer(&mut term, case.asks, case.refuse);
        assert_eq!(code, Some(case.refuse_code), "{what}；畫面：\n{}", term.screen());
        sb.assert_untouched(&what);
    }
}

/// 詢問出現後才同意：照常執行。先輸入的字也不妨礙之後的回答。
fn accepts_after_prompt(case: &Case) {
    for early in ["", "n\r"] {
        let sb = Sandbox::new(case);
        let mut term = Term::spawn(sb.command(case.args), early);
        let code = answer(&mut term, case.asks, case.accept);
        assert_eq!(code, Some(0), "{:?}；畫面：\n{}", case.args, term.screen());
        assert!((case.applied)(&sb), "{:?} 先輸入 {early:?}：應執行；畫面：\n{}", case.args, term.screen());
    }
}

/// Ctrl+D（EOF）視為拒絕，結束碼與選「否」相同。
fn eof_refuses(case: &Case) {
    let what = format!("{:?} EOF", case.args);
    let sb = Sandbox::new(case);
    let mut term = Term::spawn(sb.command(case.args), "");
    let code = answer(&mut term, case.asks, &vec!["\x04"; case.refuse.len()]);
    assert_eq!(code, Some(case.refuse_code), "{what}；畫面：\n{}", term.screen());
    sb.assert_untouched(&what);
}

/// Ctrl+C：由 SIGINT 結束、什麼都沒做，終端設定（含回顯）與啟動前相同。
fn ctrl_c_aborts(case: &Case) {
    let what = format!("{:?} Ctrl+C", case.args);
    let sb = Sandbox::new(case);
    let mut term = Term::spawn(sb.command(case.args), "y\r");
    term.wait_for(case.asks[0]);
    term.send("\x03");
    let status = term.wait_exit();
    assert_eq!(status.signal(), Some(libc::SIGINT), "{what}：{status:?}；畫面：\n{}", term.screen());
    sb.assert_untouched(&what);
    let (master, slave) = open_pty();
    let fresh = Term { child: Command::new("true").spawn().unwrap(), master, out: Default::default() };
    assert_eq!(term.local_flags(), fresh.local_flags(), "{what}：終端設定應還原");
    assert_ne!(term.local_flags() & libc::ECHO, 0, "{what}：回顯應開啟");
    drop(slave);
}

macro_rules! prompt_tests {
    ($($name:ident: $case:expr, $typed:expr;)*) => {$(
        mod $name {
            use super::*;

            #[test]
            fn typed_ahead_input_is_not_an_answer() {
                ignores_typed_ahead(&$case, &$typed);
            }

            #[test]
            fn input_after_the_prompt_is_accepted() {
                accepts_after_prompt(&$case);
            }

            #[test]
            fn eof_and_ctrl_c_do_nothing() {
                eof_refuses(&$case);
                ctrl_c_aborts(&$case);
            }
        }
    )*};
}

prompt_tests! {
    ultrareview: ULTRAREVIEW, ["y\r", "yes\r"];
    purge: PURGE, ["y\r", "yes\r"];
    purge_all: PURGE_ALL, ["y\r", "yes\r"];
    purge_each: PURGE_EACH, ["y\r", "yes\r", "y\ry\ry\r"];
    purge_all_each: PURGE_ALL_EACH, ["y\r", "yes\r", "y\ry\r"];
    import: IMPORT, ["y\r", "yes\r"];
    import_pick: IMPORT_PICK, ["y\r", "yes\r", "1\ry\r"];
    auto_mode_reset: RESET, ["y\r", "yes\r"];
}

/// 回答第一題時多打的字不得成為下一題的答案（裁決 3）。
#[test]
fn extra_lines_do_not_answer_the_next_prompt() {
    for (case, first) in [(&PURGE_EACH, "y\ry\ry\r"), (&PURGE_ALL_EACH, "y\ry\ry\r")] {
        let what = format!("{:?}", case.args);
        let sb = Sandbox::new(case);
        let mut term = Term::spawn(sb.command(case.args), "");
        term.wait_for(case.asks[0]);
        term.send(first);
        term.wait_for(case.asks[1]);
        term.assert_waiting(&what);
        assert!(!sb.data("transcripts").exists(), "{what}：第一題已同意");
        assert_eq!(answer(&mut term, &case.asks[1..], &case.refuse[1..]), Some(0), "{what}");
        assert!(sb.data("tasks").exists(), "{what}：第二題不得自動同意");
        assert_eq!(sb.read(REGISTRY), sb.before.0, "{what}：第三題不得自動同意");
    }

    let sb = Sandbox::new(&IMPORT_PICK);
    let mut term = Term::spawn(sb.command(IMPORT_PICK.args), "");
    term.wait_for(IMPORT_PICK.asks[0]);
    term.send("1\ry\r");
    term.wait_for(IMPORT_PICK.asks[1]);
    term.assert_waiting("import 選擇來源後");
    assert_eq!(answer(&mut term, &IMPORT_PICK.asks[1..], &["n\r"]), Some(0));
    sb.assert_untouched("import 選擇來源時多打 y");
}

/// SA-089（FR-069-14 (c)）：計畫在詢問之前列出不刪除的使用者檔案。
#[test]
fn purge_plan_names_remaining_user_files() {
    for case in [&PURGE, &PURGE_ALL] {
        let sb = Sandbox::new(case);
        let mut term = Term::spawn(sb.command(case.args), "");
        term.wait_for(case.asks[0]);
        let screen = term.screen();
        for place in ["~/.ommd.json", "~/.config/ommd/trusted-folders", "~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
            assert!(screen.contains(place), "{:?} 計畫缺 {place}：{screen}", case.args);
        }
        assert_eq!(answer(&mut term, case.asks, case.refuse), Some(case.refuse_code));
        sb.assert_untouched("拒絕計畫");
    }
}

/// stdin 為管線時執行 `case`，輸入 `input`。
fn piped(sb: &Sandbox, args: &[&str], input: &str) -> Output {
    let mut cmd = sb.command(args);
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // 不讀 stdin 就結束的子命令會讓寫入得到 EPIPE。
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

/// stdin 不是終端時行為不變：多行輸入依序回答多題；需要終端的照舊拒絕執行（裁決 4）。
#[test]
fn piped_stdin_behaves_as_before() {
    let sb = Sandbox::new(&PURGE_EACH);
    let out = piped(&sb, PURGE_EACH.args, "y\nn\ny\n");
    assert!(out.status.success(), "{out:?}");
    assert!(!sb.data("transcripts").exists(), "第一題 y");
    assert!(sb.data("tasks").exists(), "第二題 n");
    let registry: Value = serde_json::from_str(&sb.read(REGISTRY)).unwrap();
    assert_eq!(registry["projects"], json!({}), "第三題 y");

    let sb = Sandbox::new(&PURGE_EACH);
    let out = piped(&sb, PURGE_EACH.args, "y\n");
    assert!(out.status.success(), "{out:?}");
    assert!(!sb.data("transcripts").exists() && sb.data("tasks").exists(), "輸入用完後視為拒絕");
    assert_eq!(sb.read(REGISTRY), sb.before.0, "輸入用完後視為拒絕");

    for (case, code) in [(ULTRAREVIEW, 1), (PURGE, 1), (PURGE_ALL, 1), (IMPORT, 2), (IMPORT_PICK, 2), (RESET, 1)] {
        let what = format!("{:?} 管線", case.args);
        let sb = Sandbox::new(&case);
        let out = piped(&sb, case.args, "y\ny\n");
        assert_eq!(out.status.code(), Some(code), "{what}：{out:?}");
        sb.assert_untouched(&what);
    }
}
