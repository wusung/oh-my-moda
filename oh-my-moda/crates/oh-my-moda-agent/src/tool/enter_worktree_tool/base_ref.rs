//! `worktree.baseRef` → git 修訂版本（REQ-189 FR-189-02／07、D-152）。

use crate::code_review::git::ReviewEnv;
use crate::code_review::target::remote_default_base;

/// 解析新 worktree 的分支基礎；不執行 `git fetch`。
///
/// - `fresh`、空白：遠端的預設分支（`origin/HEAD`、`origin/main`、`origin/master`），沒有時用目前 HEAD。
/// - `head`：目前 HEAD。
/// - 其他：原樣交給 git；以 `-` 開頭的值會被當成選項，一律拒絕。
///
/// `fresh`／`head` 回傳 commit hash 而非分支名，避免 git 讓新分支追蹤 `origin/<預設分支>`。
pub(super) fn resolve(env: &ReviewEnv, configured: &str) -> anyhow::Result<String> {
    let rev = match configured.trim() {
        "" | "fresh" => remote_default_base(env).unwrap_or_else(|| "HEAD".to_string()),
        "head" => "HEAD".to_string(),
        // 設定檔的值會放進 git 的參數；git 的修訂版本不會以 `-` 開頭。
        other if other.starts_with('-') => {
            anyhow::bail!("worktree.baseRef must be a git revision, not an option: {other:?}")
        }
        other => {
            if !env.rev_exists(other) {
                ensure_has_commit(env)?;
            }
            return Ok(other.to_string());
        }
    };
    if rev == "HEAD" {
        ensure_has_commit(env)?;
    }
    let spec = format!("{rev}^{{commit}}");
    let hash = env.git(&["rev-parse", "--verify", &spec]).map_err(anyhow::Error::msg)?;
    Ok(hash.trim().to_string())
}

/// HEAD 尚無 commit 時說明原因；不是 git repo 時回傳 git 的訊息。
fn ensure_has_commit(env: &ReviewEnv) -> anyhow::Result<()> {
    env.git_dir().map_err(anyhow::Error::msg)?;
    if !env.rev_exists("HEAD") {
        anyhow::bail!(
            "the current branch has no commits yet, so there is nothing to base a worktree on; create an initial commit first"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
