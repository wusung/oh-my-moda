//! `/code-review` 的外部指令執行環境（git／gh／glab）。
//!
//! `path_env` 讓測試以 PATH 假執行檔注入 `gh`／`glab`（AC-276-04、AC-276-08），
//! 不改動行程環境變數。

use crate::repo_git;
use oh_my_moda_config::env::subprocess::sensitive_command;
use std::ffi::OsString;
use std::path::PathBuf;

/// 指令輸出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdOutput {
    pub ok: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// 執行環境：工作目錄與可選的 PATH 覆寫。
#[derive(Debug, Clone)]
pub struct ReviewEnv {
    pub repo: PathBuf,
    pub path_env: Option<OsString>,
}

impl ReviewEnv {
    pub fn new(repo: impl Into<PathBuf>) -> Self {
        Self { repo: repo.into(), path_env: None }
    }

    /// 以目前執行單元的工作目錄建立（子代理或進入 worktree 後，為該 worktree，不是行程目錄）。
    pub fn from_cwd() -> Self {
        Self::new(crate::exec_cwd::current().unwrap_or_else(|_| PathBuf::from(".")))
    }

    /// 執行 `program args...`；無法啟動時回 Err（例如找不到 `gh`）。
    pub fn run(&self, program: &str, args: &[&str]) -> Result<CmdOutput, String> {
        let mut cmd = if program == "git" {
            repo_git::command(&self.repo, args).map_err(|e| e.to_string())?
        } else {
            let mut cmd = sensitive_command(program);
            oh_my_moda_config::env::subprocess::remove_custom_headers(&mut cmd); // D-368：內部 gh／glab 不帶自訂標頭
            cmd.current_dir(&self.repo).args(args);
            repo_git::restrict_tool(&mut cmd);
            cmd
        };
        if let Some(path) = &self.path_env {
            cmd.env("PATH", path);
        }
        let out = cmd.output().map_err(|e| format!("cannot run `{program}`: {e}"))?;
        Ok(CmdOutput {
            ok: out.status.success(),
            code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }

    /// 執行 git；成功回 stdout（原樣），失敗回 stderr。
    pub fn git(&self, args: &[&str]) -> Result<String, String> {
        let out = self.run("git", args)?;
        if out.ok {
            Ok(out.stdout)
        } else {
            Err(format!("git {}: {}", args.join(" "), out.stderr))
        }
    }

    /// `git rev-parse --verify --quiet <rev>^{commit}` 是否成功。
    pub fn rev_exists(&self, rev: &str) -> bool {
        let spec = format!("{rev}^{{commit}}");
        matches!(self.run("git", &["rev-parse", "--verify", "--quiet", &spec]), Ok(o) if o.ok)
    }

    /// `git rev-parse --git-dir` 的絕對路徑。
    pub fn git_dir(&self) -> Result<PathBuf, String> {
        let dir = self.git(&["rev-parse", "--absolute-git-dir"])?;
        Ok(PathBuf::from(dir.trim()))
    }
}
