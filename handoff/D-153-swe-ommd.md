# D-153 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-153（defect，Medium，安全）：ommd 執行 `git` 時沒有移除使用者的金鑰，repo 的 git hook 讀得到。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd`（分支 `D-153-swe-ommd`，已建好）。

## 需求
- ommd 自行執行的 `git` 都用既有的 `remove_inherited_credentials` 移除金鑰；`PATH`、`HOME` 等其他變數不變。
- 所有 git 呼叫都經過 `repo_git.rs`，只有外掛安裝的 clone 例外，所以只改這兩處。
- **本單不做**：`gh`、`glab`、`build.rs`。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`，不要用 Read tool 讀整份大檔。
- Edit 只改寫明的行，不要改動相鄰行。程式碼照下文逐字抄，反斜線只照下文，不要另外加。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案，另加 1 個新檔。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/repo_git.rs`（3 處）

1. 舊：
```
use oh_my_moda_config::trust::{session_level, TrustLevel};
```
新：
```
use oh_my_moda_config::env::subprocess::remove_inherited_credentials;
use oh_my_moda_config::trust::{session_level, TrustLevel};
```

2. 舊：
```
        let mut cmd = Command::new("git");
        cmd.current_dir(dir).args(args);
```
新：
```
        let mut cmd = git_without_credentials();
        cmd.current_dir(dir).args(args);
```

3. 舊：
```
fn restricted(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
```
新：
```
/// `git` 及它執行的 hook、filter 都不繼承使用者的金鑰（D-153）。
fn git_without_credentials() -> Command {
    let mut cmd = Command::new("git");
    remove_inherited_credentials(&mut cmd);
    cmd
}

fn restricted(dir: &Path) -> Command {
    let mut cmd = git_without_credentials();
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install/git_install.rs`（2 處）

1. 舊：
```
use super::git_source::GitSource;
```
新：
```
use super::git_source::GitSource;
use oh_my_moda_config::env::subprocess::remove_inherited_credentials;
```

2. 舊：
```
    let out = std::process::Command::new("git")
        .args(["clone",
```
新：
```
    let mut git = std::process::Command::new("git");
    remove_inherited_credentials(&mut git); // D-153
    let out = git
        .args(["clone",
```

## 步驟 3：新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d153_git_credentials.rs`
```
//! D-153：ommd 執行的 `git` 不繼承使用者的金鑰，repo 的 git hook 讀不到。
#![cfg(unix)]

mod d114_support;

use d114_support::{Sandbox, ENTER_WORKTREE};
use oh_my_moda_config::env::SENSITIVE_ENV_VARS;

/// 不該繼承的變數都設成假值（其中一個會信任資料夾，hook 才會執行），另設一個應保留的變數。
fn sandbox() -> Sandbox {
    let mut sb = Sandbox::new();
    sb.repo("proj");
    for name in SENSITIVE_ENV_VARS {
        sb.env(name, "1");
    }
    sb.env("D153_KEPT", "1");
    sb
}

/// 建立腳本 `bin/<name>`：記下收到的環境變數，再以 `code` 結束。
fn record_env(sb: &Sandbox, name: &str, code: i32) {
    sb.script(name, &format!("env > '{}'\nexit {code}", sb.path("env.txt").display()));
}

#[track_caller]
fn assert_no_credentials(sb: &Sandbox) {
    let env = std::fs::read_to_string(sb.path("env.txt")).expect("腳本沒有執行");
    let names: Vec<&str> = env.lines().filter_map(|line| Some(line.split_once('=')?.0)).collect();
    for kept in ["PATH", "HOME", "D153_KEPT"] {
        assert!(names.contains(&kept), "{kept}：{names:?}");
    }
    for removed in SENSITIVE_ENV_VARS {
        assert!(!names.contains(removed), "{removed}");
    }
}

#[test]
fn post_checkout_hook_gets_no_credentials() {
    for args in [&["-p", ENTER_WORKTREE, "--permission-mode", "bypassPermissions"][..], &["-p", "hi", "--worktree", "one"]] {
        let sb = sandbox();
        record_env(&sb, "post-checkout", 0);
        sb.git("proj", &["config", "core.hooksPath", sb.path("bin").to_str().unwrap()]);
        let run = sb.run(args);
        assert_eq!(run.code, Some(0), "{args:?}：{}{}", run.stdout, run.stderr);
        assert_no_credentials(&sb);
    }
}

/// 以假的 `git` 記錄 `plugin install` 執行 clone 時的環境。
#[test]
fn plugin_clone_gets_no_credentials() {
    let mut sb = sandbox();
    record_env(&sb, "git", 1);
    let path = format!("{}:{}", sb.path("bin").display(), std::env::var("PATH").unwrap());
    sb.env("PATH", &path);
    let run = sb.run(&["plugin", "install", "owner/demo"]);
    assert!(run.stderr.contains("PLG_INSTALL_GIT_CLONE"), "{}{}", run.stdout, run.stderr);
    assert_no_credentials(&sb);
}
```

## 步驟 4：usage
用 Bash 執行下列指令，不要自行搜尋其他 usage.md：
`perl -pi -e 'print and $_ = "- ommd 自行執行的 `git`，以及它觸發的 git hook（D-153）\n" if /^- 外掛的安裝命令（SKILL\.md 的/' /home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd/docs/usage.md`

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd diff`。應為 3 個檔（新檔不在內）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd commit -m 'D-153: ommd 執行的 git 不繼承使用者的金鑰（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-153-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-153-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit hash：7e8282f288ec6d76b991a2605ad13017e6dff89a

第 4 項原始輸出：
```
=== status ===

=== show --stat ===
commit 7e8282f288ec6d76b991a2605ad13017e6dff89a
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 00:01:35 2026 +0800

    D-153: ommd 執行的 git 不繼承使用者的金鑰（試跑）

 docs/usage.md                                      |  1 +
 oh-my-moda/crates/oh-my-moda-agent/src/repo_git.rs | 12 ++++-
 .../src/commands/plugin/install/git_install.rs     |  5 +-
 .../oh-my-moda-cli/tests/d153_git_credentials.rs   | 59 ++++++++++++++++++++++
 4 files changed, 74 insertions(+), 3 deletions(-)
```

測試：未跑測試（未執行 cargo test）。
