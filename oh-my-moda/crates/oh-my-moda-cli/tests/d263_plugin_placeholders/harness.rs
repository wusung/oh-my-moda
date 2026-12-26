//! 沙盒：HOME、cwd、受管理設定、暫存目錄都在 tempdir。git 位址以 `insteadOf` 改寫到本機裸庫；
//! 其他協定一律由 git 拒絕，HTTP 代理指向沒有服務的本機埠，不會連到外部。

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// 斷言結束碼；失敗時印出全部輸出。
    pub fn code(self, want: i32) -> Self {
        assert_eq!(self.code, Some(want), "stdout:\n{}\nstderr:\n{}", self.stdout, self.stderr);
        self
    }

    pub fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

pub struct Sandbox {
    _dir: tempfile::TempDir,
    pub root: PathBuf,
}

impl Sandbox {
    pub fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d263-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["home/.ommd/plugins", "proj", "tmp", "mirror/owner"] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        let s = Self { _dir: dir, root };
        s.put("managed.json", "{}");
        s
    }

    pub fn put(&self, rel: &str, text: impl ToString) {
        let path = self.root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text.to_string()).unwrap();
    }

    pub fn path(&self, rel: &str) -> String {
        self.root.join(rel).display().to_string()
    }

    pub fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap()
    }

    /// `proj/<name>`：含一個技能的正確外掛。
    pub fn plugin(&self, name: &str) -> String {
        self.put(&format!("proj/{name}/.claude-plugin/plugin.json"), json!({"name": name}));
        self.put(&format!("proj/{name}/skills/a/SKILL.md"), "---\nname: a\ndescription: d\n---\nbody");
        self.path(&format!("proj/{name}"))
    }

    pub fn ommd(&self, args: &[&str]) -> Run {
        self.ommd_with(args, &[])
    }

    /// 同 [`Self::ommd`]，另外設定或覆寫環境變數。
    pub fn ommd_with(&self, args: &[&str], vars: &[(&str, &str)]) -> Run {
        let base = format!("file://{}/", self.root.join("mirror").display());
        let out = Command::new("timeout")
            .arg("60")
            .arg(env!("CARGO_BIN_EXE_ommd"))
            .args(args)
            .current_dir(self.root.join("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.root.join("home"))
            .env("OMMD_TMPDIR", self.root.join("tmp"))
            .env("OMMD_SESSIONS_DIR", self.root.join("sessions"))
            .env("OMMD_MEMORY_DIR", self.root.join("mem"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.root.join("managed.json"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_BASE_URL", "http://127.0.0.1:1")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("HTTP_PROXY", "http://127.0.0.1:1")
            .env("HTTPS_PROXY", "http://127.0.0.1:1")
            .env("GIT_ALLOW_PROTOCOL", "file")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", format!("url.{base}.insteadOf"))
            .env("GIT_CONFIG_VALUE_0", "https://github.com/")
            .env("LC_ALL", "C.UTF-8")
            .envs(vars.iter().copied())
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        Run {
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    // ---- 安裝紀錄 ----

    pub fn registry(&self) -> String {
        self.read("home/.ommd/plugins/registry.json")
    }

    pub fn set_registry(&self, plugins: Value) {
        self.put("home/.ommd/plugins/registry.json", json!({ "plugins": plugins }));
    }

    // ---- MCP ----

    /// 使用者層設定一個啟動時寫入 `mcp-ran` 的伺服器。
    pub fn add_mcp_server(&self) {
        let server = json!({"type": "stdio", "command": "python3", "args": ["-I", FAKE_MCP],
                            "env": {"FAKE_MCP_SPAWN_LOG": self.path("mcp-ran")}});
        self.put("home/.claude.json", json!({"mcpServers": {"marker": server}}));
    }

    pub fn mcp_ran(&self) -> bool {
        self.root.join("mcp-ran").exists()
    }

    // ---- git ----

    /// 建立裸庫 `owner/<name>`，內容為 `body`；已存在時推送新版。
    pub fn publish(&self, name: &str, body: &str) {
        let work = self.root.join("mirror").join(format!("work-{name}"));
        let bare = self.root.join("mirror/owner").join(format!("{name}.git"));
        let bare_path = bare.to_str().unwrap();
        self.put(&format!("mirror/work-{name}/SKILL.md"), skill(name, body));
        if bare.exists() {
            git(&["commit", "-q", "-am", body], &work);
            git(&["push", "-q", bare_path, "main"], &work);
        } else {
            git(&["init", "-q", "-b", "main"], &work);
            git(&["add", "."], &work);
            git(&["commit", "-q", "-m", body], &work);
            git(&["clone", "-q", "--bare", ".", bare_path], &work);
        }
    }

    /// 從 git 安裝的外掛 `name` 的 SKILL.md 位置。
    pub fn installed(&self, name: &str) -> String {
        format!("home/.ommd/plugins/git/github.com/owner/{name}/SKILL.md")
    }
}

pub fn skill(name: &str, body: &str) -> String {
    format!("---\nname: {name}\ndescription: d\n---\n{body}")
}

fn git(args: &[&str], cwd: &Path) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(cwd)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}
