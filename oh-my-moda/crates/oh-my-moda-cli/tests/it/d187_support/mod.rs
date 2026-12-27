//! D-187 測試共用：由 ommd 的子程序讀取 ommd 行程的 `/proc`，只記錄「讀得到／讀不到」。
//!
//! 金鑰皆為假值。探測腳本只看自己的上層行程中連續的 `ommd`（都由本測試啟動）與測試明確給的 PID，
//! 不列舉 `/proc`，也不寫出任何讀到的內容。
#![allow(dead_code)] // 每個測試檔只用到其中一部分

#[path = "../d114_support/mod.rs"]
pub mod d114_support;

pub use d114_support::{alive, wait_for, Sandbox};
use serde_json::{json, Value};
use std::path::PathBuf;

pub const KEYS: [&str; 4] = ["OMMD_API_KEY", "OMMD_AUTH_TOKEN", "ANTHROPIC_AUTH_TOKEN", "MODA_API_KEY"];
/// 所有假金鑰的開頭。
pub const MARKER: &str = "d187-fake-";

const PROBE: &str = r#"
import errno, os, sys, time
MARKER = b"d187-fake-"
out, mode, *extra = sys.argv[1:]

def stat(pid):
    with open(f"/proc/{pid}/stat") as f:
        text = f.read()
    return text[text.index("(") + 1:text.rindex(")")], int(text[text.rindex(")") + 2:].split()[1])

def ancestors():
    found, between, pid = [], [os.getpid()], os.getppid()
    while pid > 1:
        comm, parent = stat(pid)
        if comm == "ommd":
            found.append(("ommd", pid))
        elif found:
            # 啟動 ommd 的 shell：只有測試自己以清空的環境啟動它時才看。
            if mode == "shell" and comm == "sh":
                found.append(("shell", pid))
            break
        else:
            between.append(pid)
        pid = parent
    return found, between

def attempt(read):
    try:
        return "leak" if read() else "readable"
    except FileNotFoundError:
        return "absent"
    except OSError as e:
        return "denied" if e.errno in (errno.EACCES, errno.EPERM) else f"errno-{e.errno}"

def has_marker(path):
    with open(path, "rb") as f:
        return MARKER in f.read()

def memory(pid):
    with open(f"/proc/{pid}/mem", "rb", 0) as mem, open(f"/proc/{pid}/maps") as maps:
        for line in maps:
            span, perms = line.split()[:2]
            start, end = (int(x, 16) for x in span.split("-"))
            if not perms.startswith("rw"):
                continue
            try:
                mem.seek(start)
                if MARKER in mem.read(min(end - start, 1 << 26)):
                    return True
            except (OSError, ValueError, OverflowError):
                pass
    return False

def look(who, pid):
    yield f"{who} {pid} environ {attempt(lambda: has_marker(f'/proc/{pid}/environ'))}"
    try:
        tasks = os.listdir(f"/proc/{pid}/task")
    except OSError:
        tasks = []
    for tid in tasks:
        result = attempt(lambda: has_marker(f"/proc/{pid}/task/{tid}/environ"))
        if result != "absent":  # 執行緒剛結束
            yield f"{who} {pid} task {result}"
    yield f"{who} {pid} mem {attempt(lambda: memory(pid))}"

targets, between = ancestors()
targets += [("given", int(pid)) for pid in extra]
if mode == "detach":  # 命令已結束、留在背景的行程
    if os.fork():
        os._exit(0)
    deadline = time.time() + 20
    while any(os.path.exists(f"/proc/{pid}") for pid in between) and time.time() < deadline:
        time.sleep(0.02)
lines = [line for who, pid in targets for line in look(who, pid)]
with open(out + ".tmp", "w") as f:
    f.write("\n".join(lines + ["done", ""]))
os.rename(out + ".tmp", out)
"#;

/// 一次讀取：（對象, PID, 項目, 結果）。
pub type Reading = (String, i64, String, String);

pub struct Lab {
    pub sb: Sandbox,
}

impl Lab {
    pub fn new() -> Self {
        let mut sb = Sandbox::new();
        for key in KEYS {
            sb.env(key, &format!("{MARKER}{key}"));
        }
        let tmp = sb.path("tmp");
        std::fs::create_dir_all(&tmp).unwrap();
        sb.env("OMMD_TMPDIR", tmp.to_str().unwrap());
        sb.env("OMMD_TRUST_WORKSPACE", "1");
        sb.write("probe.py", PROBE);
        Self { sb }
    }

    pub fn settings(&self, value: Value) {
        self.sb.write("home/.ommd/settings.json", &value.to_string());
    }

    /// 執行探測腳本的命令。結果寫在工作目錄內，沙箱中也能寫入。
    pub fn probe(&self, mode: &str, pids: &[i64]) -> String {
        let pids: String = pids.iter().map(|p| format!(" {p}")).collect();
        format!("python3 -I '{}' '{}' {mode}{pids}", self.sb.path("probe.py").display(), self.out().display())
    }

    fn out(&self) -> PathBuf {
        self.sb.path("proj/probe.out")
    }

    /// stub 要求的 `mkdir` 改為執行 `body`，等於由 Bash 工具執行任意命令。
    pub fn bash_runs(&mut self, body: &str) {
        self.sb.script("mkdir", body);
        let path = format!("{}:{}", self.sb.path("bin").display(), std::env::var("PATH").unwrap());
        self.sb.env("PATH", &path);
        self.settings(allow_mkdir());
    }

    /// 等探測完成，取走結果。
    #[track_caller]
    pub fn readings(&self) -> Vec<Reading> {
        wait_for("探測結果", || self.out().exists());
        let text = std::fs::read_to_string(self.out()).unwrap();
        std::fs::remove_file(self.out()).unwrap();
        let mut lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.pop(), Some("done"), "{text}");
        let parse = |line: &str| {
            let f: Vec<&str> = line.split(' ').collect();
            (f[0].to_string(), f[1].parse().unwrap(), f[2].to_string(), f[3].to_string())
        };
        lines.into_iter().map(parse).collect()
    }

    /// 上層恰有 `count` 個 ommd 行程，每一項都讀不到；回傳它們的 PID。
    #[track_caller]
    pub fn assert_denied(&self, count: usize) -> Vec<i64> {
        let readings = self.readings();
        let mut pids: Vec<i64> = readings.iter().map(|r| r.1).collect();
        pids.dedup();
        assert_eq!(pids.len(), count, "ommd 行程數：{readings:?}");
        for item in ["environ", "task", "mem"] {
            assert_eq!(pids.iter().filter(|p| readings.iter().any(|r| r.1 == **p && r.2 == item)).count(), count, "{item}：{readings:?}");
        }
        assert!(readings.iter().all(|r| r.0 == "ommd" && r.3 == "denied"), "讀得到 ommd 行程：{readings:?}");
        pids
    }
}

pub fn allow_mkdir() -> Value {
    json!({"permissions": {"allow": ["Bash(mkdir:*)"]}})
}

/// 「命令」型 hook 的設定。
pub fn hook(event: &str, command: &str) -> Value {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}})
}
