//! D-114 測試共用：隔離 HOME、假金鑰、127.0.0.1 stub 與 git repo 工具。
#![allow(dead_code)]

mod proc;
pub mod pty;
mod stub;
pub mod submodule;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

#[allow(unused_imports)] // 每個測試檔只用到其中一部分
pub use stub::{ENTER_NAME, ENTER_PATH, ENTER_WORKTREE, RUN_MKDIR, SLOW, THEN_EXIT, THEN_WRITE};

pub const DIALOG: &str = "Trust this folder?";
pub const PARENT_DIALOG: &str = "An earlier Yes doesn't cover it.";
pub const NOT_STARTED: &str = "ommd didn't start because this folder isn't trusted.";
pub const READY: &str = "Type /help for available commands.";
/// 專案設定：允許 stub 要求的 `mkdir`。
pub const ALLOW_MKDIR: &str = r#"{"permissions":{"allow":["Bash(mkdir:*)"]}}"#;

pub struct Sandbox {
    _dir: tempfile::TempDir,
    root: PathBuf,
    stub: stub::Stub,
    envs: Vec<(String, String)>,
    cwd: PathBuf,
}

pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Sandbox {
    /// 工作目錄為 `proj`（不是 git repo），未受信任。
    pub fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d114-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd", "proj", "mem", "marks"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("managed.json"), "{}").unwrap();
        let stub = stub::Stub::start(root.join("made"));
        let cwd = root.join("proj");
        Self { _dir: dir, root, stub, envs: Vec::new(), cwd }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    pub fn cwd(&mut self, rel: &str) {
        self.cwd = self.path(rel);
        std::fs::create_dir_all(&self.cwd).unwrap();
    }

    pub fn env(&mut self, key: &str, value: &str) {
        self.envs.push((key.into(), value.into()));
    }

    /// 之後啟動的行程不再帶 `key`。
    pub fn unenv(&mut self, key: &str) {
        self.envs.retain(|(k, _)| k != key);
    }

    pub fn write(&self, rel: &str, content: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub fn trust(&self, rels: &[&str]) {
        let text: String = rels.iter().map(|r| format!("{}\n", self.path(r).display())).collect();
        self.write("home/.config/ommd/trusted-folders", &text);
    }

    pub fn trust_list(&self) -> String {
        std::fs::read_to_string(self.path("home/.config/ommd/trusted-folders")).unwrap_or_default()
    }

    /// 執行後才會建立的標記檔。
    pub fn mark(&self, name: &str) -> PathBuf {
        self.path("marks").join(name)
    }

    pub fn marks(&self) -> Vec<String> {
        let entries = std::fs::read_dir(self.path("marks")).unwrap();
        let mut names: Vec<String> = entries.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    pub fn clear_marks(&self) {
        for name in self.marks() {
            std::fs::remove_file(self.mark(&name)).unwrap();
        }
    }

    /// 建立標記檔的命令。
    pub fn touch(&self, name: &str) -> String {
        format!("touch '{}'", self.mark(name).display())
    }

    /// 含 `Stop` hook 與 `statusLine` 的設定內容；標記檔名加上 `who`。
    pub fn commands_json(&self, who: &str) -> String {
        serde_json::json!({
            "hooks": {"Stop": [{"hooks": [{"type": "command", "command": self.touch(&format!("{who}-hook"))}]}]},
            "statusLine": {"type": "command", "command": self.touch(&format!("{who}-status"))},
        })
        .to_string()
    }

    /// 寫入可執行的腳本，執行時建立標記檔。
    pub fn script(&self, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = self.path("bin").join(name);
        self.write(&format!("bin/{name}"), &format!("#!/bin/sh\n{}\n{body}\n", self.touch(name)));
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    pub fn git(&self, dir: &str, args: &[&str]) {
        let out = Command::new("git")
            .current_dir(self.path(dir))
            .env("HOME", self.path("home"))
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.fsmonitor=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// 在 `dir` 建立含一個 commit 的 repo。
    pub fn repo(&self, dir: &str) {
        self.write(&format!("{dir}/a.txt"), "one\n");
        self.git(dir, &["init", "-q", "-b", "main"]);
        self.git(dir, &["add", "a.txt"]);
        self.git(dir, &["commit", "-q", "-m", "init"]);
    }

    /// repo 設定的 `core.fsmonitor` 指向會建立標記檔的程式。
    pub fn fsmonitor(&self, dir: &str) {
        let script = self.script("fsmonitor", "exit 1");
        self.git(dir, &["config", "core.fsmonitor", script.to_str().unwrap()]);
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env_clear()
            .current_dir(&self.cwd)
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            // D-287：登記根目錄固定在本 tempdir，不觸碰真實家目錄（僅測試建置生效）。
            .env("OMMD_TEST_REGISTRY_ROOT", self.path("registry"))
            .env("OMMD_MEMORY_DIR", self.path("mem"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.stub.port))
            .env("OMMD_AUTH_TOKEN", "sk-fake-d114")
            .env("OMMD_MODEL", "moda")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .envs(self.envs.iter().map(|(k, v)| (k, v)))
            .args(args);
        cmd
    }

    /// 沒有終端機；stdin 為 /dev/null；有時限。
    #[track_caller]
    pub fn run(&self, args: &[&str]) -> Run {
        proc::run(self.command(args))
    }

    pub fn hits(&self) -> usize {
        self.stub.hits()
    }

    pub fn requests(&self) -> Vec<String> {
        self.stub.requests()
    }

    /// 等到含 `SLOW` 的模型請求超過 `baseline` 個；回傳當時的個數。
    /// 每個行程送出一個後就停著等回應，不會再送；啟動時的 `GET` 不含 `SLOW`，不計入。
    #[track_caller]
    pub fn wait_slow_requests(&self, what: &str, baseline: usize) -> usize {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let count = self.requests().iter().filter(|r| r.contains(SLOW)).count();
            if count > baseline {
                return count;
            }
            assert!(Instant::now() < deadline, "逾時：{what}（SLOW 請求：基準 {baseline}，目前 {count}）");
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    /// 放行所有等待中的 `SLOW` 回應。
    pub fn release(&self) {
        self.stub.release();
    }

    /// stub 要求建立的資料夾；存在表示 `mkdir` 真的執行了。
    pub fn made(&self) -> PathBuf {
        self.path("made")
    }

    // ---- 背景工作階段 ----

    pub fn records(&self) -> Vec<serde_json::Value> {
        let Ok(entries) = std::fs::read_dir(self.path("home/.moda/background-sessions")) else { return Vec::new() };
        entries
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .filter_map(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok())
            .collect()
    }

    pub fn record(&self, id: &str) -> serde_json::Value {
        self.records().into_iter().find(|r| r["short_id"] == id).unwrap_or_else(|| panic!("沒有紀錄 {id}"))
    }

    pub fn edit_record(&self, id: &str, edit: impl FnOnce(&mut serde_json::Value)) {
        let mut record = self.record(id);
        edit(&mut record);
        let file = format!("home/.moda/background-sessions/{}.json", record["id"].as_str().unwrap());
        self.write(&file, &record.to_string());
    }

    /// 啟動背景工作階段並等到它開始執行、記下對話；回傳短識別碼。
    pub fn background(&self, args: &[&str]) -> String {
        let before: Vec<_> = self.records().iter().map(|r| r["short_id"].clone()).collect();
        let started = self.run(&[&["--background"], args].concat());
        assert_eq!(started.code, Some(0), "{}{}", started.stdout, started.stderr);
        self.write("bg.log", &format!("{}{}", started.stdout, started.stderr));
        let mut id = String::new();
        wait_for("背景工作階段開始", || {
            let found = self.records().into_iter().find(|r| !before.contains(&r["short_id"]) && r["conversation_id"].is_string());
            id = found.map(|r| r["short_id"].as_str().unwrap().to_string()).unwrap_or_default();
            !id.is_empty()
        });
        id
    }

    pub fn pid(&self, id: &str) -> i64 {
        self.record(id)["pid"].as_i64().expect("pid")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.stub.release();
        for record in self.records() {
            if let Some(pgid) = record["pgid"].as_i64().filter(|_| record["exit_code"].is_null()) {
                // SAFETY: 只對本測試建立、尚未結束的背景行程群組送訊號。
                unsafe { libc::killpg(pgid as i32, libc::SIGKILL) };
            }
        }
    }
}

pub fn alive(pid: i64) -> bool {
    // SAFETY: 訊號 0 只檢查行程是否存在。
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

#[track_caller]
pub fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !done() {
        assert!(Instant::now() < deadline, "逾時：{what}");
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// FR-293-04 的完整文字。
pub fn no_terminal_text(folder: &Path) -> String {
    format!(
        "Error: this folder is not trusted: {}\n\
         Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.\n",
        folder.display()
    )
}

/// FR-293-10 的完整一行。
pub fn ignored_text(count: &str, file: &str) -> String {
    format!(
        "Ignoring {count} from {file}: this folder is not trusted. \
         Run ommd in a terminal here once and choose Yes, or add --trust-workspace."
    )
}
