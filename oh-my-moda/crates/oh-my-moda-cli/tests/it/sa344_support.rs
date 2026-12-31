//! SA-344 第 2 批的共用沙盒。purge 會刪除使用者資料：環境清空，HOME 與所有資料目錄都在暫存目錄。

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// 假金鑰；任何輸出都不得出現。
pub(crate) const SECRET: &str = "FAKE-KEY-MARKER";
pub(crate) const STATE: &str = "home/.ommd.json";
pub(crate) const TRUST: &str = "home/.config/ommd/trusted-folders";
pub(crate) const SESSIONS: &str = "home/.moda/sessions";

pub(crate) struct Sandbox {
    _tmp: tempfile::TempDir,
    pub(crate) root: PathBuf,
}

impl Sandbox {
    pub(crate) fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-sa344-").tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        for dir in [SESSIONS, "home/.config/ommd", "registry", "work/app/sub", "work/app-2"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("managed.json"), "{}").unwrap();
        Self { _tmp: tmp, root }
    }

    pub(crate) fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    pub(crate) fn text(&self, rel: &str) -> String {
        self.path(rel).to_str().unwrap().to_string()
    }

    pub(crate) fn write(&self, rel: &str, content: &str) -> PathBuf {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    pub(crate) fn command(&self, cwd: &str, args: &[&str]) -> Command {
        let home = self.path("home").canonicalize().unwrap();
        let tmp = std::env::temp_dir().canonicalize().unwrap();
        assert!(home.starts_with(&tmp) && home != tmp, "HOME 不在暫存目錄：{}", home.display());
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path(cwd))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", home)
            .env("OMMD_SESSIONS_DIR", self.path(SESSIONS))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_TMPDIR", "/dev/null")
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_TEST_REGISTRY_ROOT", self.path("registry"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("LC_ALL", "C.UTF-8")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        cmd
    }

    /// 會真的刪除的案例執行前呼叫：`HOME` 是沙盒內的絕對路徑，沙盒內的連結都不指向沙盒外。
    pub(crate) fn guard(&self) {
        let home = self.path("home");
        assert!(home.is_absolute() && home.canonicalize().unwrap().starts_with(&self.root), "{}", home.display());
        assert_links_inside(&self.root, &self.root);
    }

    /// 執行 `ommd purge`；檢查輸出不含假金鑰。
    pub(crate) fn run(&self, args: &[&str]) -> Output {
        let out = self.command(".", &[&["purge"], args].concat()).output().unwrap();
        assert!(!shown(&out).contains(SECRET), "不得印出金鑰：{out:?}");
        out
    }

    /// 執行 purge 並要求成功，回傳 stdout。
    pub(crate) fn purge(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?}：{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// `~/.ommd.json`：`projects` 的鍵為 `root` 下的路徑，各有一個含假金鑰的 MCP 伺服器。
    pub(crate) fn seed_state(&self, projects: &[&str]) -> Value {
        let entry = |name: &str| {
            json!({"mcpServers": {name: {"command": "srv", "env": {"K": SECRET}, "headers": {"Authorization": SECRET}}}, "unknown": [1, null]})
        };
        let projects: BTreeMap<String, Value> = projects.iter().map(|p| (self.text(p), entry(p))).collect();
        let state = json!({"customKey": {"big": 18446744073709551615u64, "x": [true, 1.5]}, "projects": projects});
        let path = self.write(STATE, &state.to_string());
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        state
    }

    pub(crate) fn state(&self) -> Value {
        serde_json::from_slice(&fs::read(self.path(STATE)).unwrap()).unwrap()
    }

    /// `~/.ommd.json` 中 `root` 下的專案路徑。
    pub(crate) fn state_projects(&self) -> Vec<String> {
        let state = self.state();
        let prefix = format!("{}/", self.root.display());
        state["projects"].as_object().unwrap().keys().map(|k| k.strip_prefix(&prefix).unwrap_or(k).to_string()).collect()
    }

    /// 直接寫入一個會話（紀錄檔與逐字稿），回傳 id。
    pub(crate) fn seed_session(&self, n: u32, cwd: &str) -> String {
        let id = format!("{n:08x}-0000-4000-8000-000000000000");
        let record = json!({"id": id, "created_unix": 1, "last_used_unix": 1, "runs": 1, "cwd": self.path(cwd)});
        self.write(&format!("{SESSIONS}/{id}.json"), &record.to_string());
        self.write(&format!("{SESSIONS}/{id}.messages.jsonl"), "{}\n");
        id
    }

    /// purge 會動到的所有檔案（相對路徑 → 內容；連結以目標表示）。
    pub(crate) fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        for rel in [STATE, "home/.claude.json", "home/.claude/projects", "home/.config/ommd", "home/.moda/sessions", "home/.moda/background-sessions", "work"] {
            collect(&self.path(rel), &self.root, &mut files);
        }
        files
    }
}

fn assert_links_inside(dir: &Path, root: &Path) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let meta = fs::symlink_metadata(&path).unwrap();
        if meta.is_symlink() {
            let target = path.canonicalize().unwrap();
            assert!(target.starts_with(root), "連結指向沙盒外：{} → {}", path.display(), target.display());
        } else if meta.is_dir() {
            assert_links_inside(&path, root);
        }
    }
}

fn collect(path: &Path, root: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(meta) = fs::symlink_metadata(path) else { return };
    let name = path.strip_prefix(root).unwrap().display().to_string();
    if meta.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            collect(&entry.unwrap().path(), root, files);
        }
    } else if meta.is_symlink() {
        files.insert(name, fs::read_link(path).unwrap().into_os_string().into_encoded_bytes());
    } else {
        files.insert(name, fs::read(path).unwrap());
    }
}

/// stdout 接 stderr。
pub(crate) fn shown(out: &Output) -> String {
    [&out.stdout, &out.stderr].map(|bytes| String::from_utf8_lossy(bytes).into_owned()).concat()
}

pub(crate) fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

/// 目錄不可寫時仍能建立檔案（以 root 執行）：無法測試寫入失敗。
pub(crate) fn can_write_anyway(dir: &Path) -> bool {
    let probe = dir.join("probe");
    fs::write(&probe, "").is_ok_and(|()| fs::remove_file(probe).is_ok())
}
