# SA-182-7（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第七步：以 `trustedExternalRules` 核准外部規則（REQ-182 FR-182-08）。接續 SA-182-6-swe-ommd 的 9dbdbaa51。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd`（分支 `SA-182-7-swe-ommd`，已建好）。

## 需求
- 規則連結到專案外（user 規則為規則目錄外）時，只有 user 或 managed 設定的 `trustedExternalRules` 列出才載入；專案、local 設定無效。
- 項目是絕對路徑；結尾 `/` 表示整個目錄，否則只涵蓋那一個檔案。
- 外部規則有 `paths` 時不載入。
- 指向 `/net`、`/Network` 的連結一律不跟隨，列在清單也一樣。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 9 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trusted_external_rules.rs`
```
//! SA-182（REQ-182 FR-182-08）：`trustedExternalRules`，可以載入的外部規則檔。
//! 只看 managed 與 user 層：專案不得自行核准外部來源。

use crate::denied_mcp::SettingsLayer;
use crate::link_registry::canonicalize;
use serde_json::Value;
use std::path::Path;

const KEY: &str = "trustedExternalRules";

/// `real` 是規則檔或目錄不含連結的實際路徑。
pub fn allows(real: &Path) -> bool {
    let files = crate::settings::broken_files::read_policy_files();
    entries(&files.layers).iter().any(|entry| covers(entry, real))
}

fn entries(layers: &[SettingsLayer]) -> Vec<&str> {
    let own = layers.iter().filter(|source| matches!(source.layer.as_str(), "managed" | "user"));
    own.filter_map(|source| source.value.get(KEY)?.as_array()).flatten().filter_map(Value::as_str).collect()
}

/// 結尾是 `/` 的項目涵蓋該目錄之下的全部，其他項目只涵蓋那一個檔案。項目本身可以是連結。
fn covers(entry: &str, real: &Path) -> bool {
    let trusted = Path::new(entry);
    if !trusted.is_absolute() {
        return false;
    }
    let resolved = canonicalize(trusted).ok();
    let mut places = std::iter::once(trusted).chain(resolved.as_deref());
    places.any(|place| if entry.ends_with('/') { real.starts_with(place) } else { real == place && !real.is_dir() })
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trusted_external_rules/tests.rs`
```
use super::*;
use serde_json::json;

fn layer(name: &str, entry: &str) -> SettingsLayer {
    SettingsLayer { layer: name.to_string(), path: "/cfg.json".into(), value: json!({"trustedExternalRules": [entry, 1]}) }
}

#[test]
fn only_managed_and_user_settings_count() {
    let names = ["custom", "local", "project", "user", "managed"];
    let layers: Vec<SettingsLayer> = names.iter().map(|name| layer(name, &format!("/{name}/"))).collect();
    assert_eq!(entries(&layers), ["/user/", "/managed/"]);
}

#[test]
fn a_trailing_slash_covers_the_directory() {
    assert!(covers("/opt/team/", Path::new("/opt/team/a/b.md")) && covers("/opt/team/", Path::new("/opt/team")));
    assert!(!covers("/opt/team/", Path::new("/opt/team-other/a.md")));
    assert!(covers("/opt/team/a.md", Path::new("/opt/team/a.md")));
    assert!(!covers("/opt/team", Path::new("/opt/team/a.md")));
    assert!(!covers("opt/team/", Path::new("/opt/team/a.md")) && !covers("", Path::new("/a.md")));
}

#[test]
fn an_entry_may_be_a_link_but_a_directory_needs_the_slash() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let (real, link) = (root.join("real"), root.join("link"));
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    assert!(covers(&format!("{}/", link.display()), &real.join("a.md")));
    assert!(!covers(&real.display().to_string(), &real));
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/network.rs`
```
//! SA-182（REQ-182 FR-182-08）：指向網路路徑的連結一律不跟隨。

use std::path::Path;

/// 自動掛載的網路目錄。
pub(super) fn is_network(path: &Path) -> bool {
    path.starts_with("/net") || path.starts_with("/Network")
}

/// 沿著 `path` 的連結逐一查看目標，不開啟目標本身，所以不會觸發掛載。`inside` 之內的位置不算。
pub(super) fn leads_to_network(path: &Path, inside: &Path) -> bool {
    let mut at = path.to_path_buf();
    // 與作業系統相同，最多 40 層；更多時由之後的解析回報錯誤。
    for _ in 0..40 {
        let Ok(target) = std::fs::read_link(&at) else { return false };
        at = at.parent().unwrap_or(Path::new("/")).join(target);
        if is_network(&at) && !at.starts_with(inside) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests;
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/network/tests.rs`
```
use super::*;
use std::os::unix::fs::symlink;

#[test]
fn links_are_followed_by_name_only() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    symlink("/net/host/a.md", at("direct")).unwrap();
    symlink("direct", at("chain")).unwrap();
    symlink("/Network/host", at("mac")).unwrap();
    symlink("/network/host", at("other")).unwrap();
    symlink("loop", at("loop")).unwrap();
    std::fs::write(at("file"), "").unwrap();
    let inside = Path::new("/proj");
    for name in ["direct", "chain", "mac"] {
        assert!(leads_to_network(&at(name), inside), "{name}");
    }
    for name in ["other", "loop", "file", "missing"] {
        assert!(!leads_to_network(&at(name), inside), "{name}");
    }
    assert!(!leads_to_network(&at("direct"), Path::new("/net/host")));
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod trust;
```
新：
```
pub mod trust;
pub mod trusted_external_rules;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md.rs`（1 處，用 Edit）

1. 舊：
```
mod excludes;
```
新：
```
mod excludes;
mod network;
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`（10 處，用 Edit）

1. 舊：
```
use super::excludes::Excludes;
```
新：
```
use super::excludes::Excludes;
use super::network::{is_network, leads_to_network};
```

2. 舊：
```
use oh_my_moda_config::link_registry::{canonicalize, read_to_string};
```
新：
```
use oh_my_moda_config::link_registry::{canonicalize, read_to_string};
use oh_my_moda_config::trusted_external_rules;
```

3. 舊：
```
        let Ok(content) = read_to_string(&path) else { continue };
```
新：
```
        let (Some(base), Ok(content)) = (base, read_to_string(&path)) else { continue };
```

4. 舊：
```
/// 所有規則檔，依載入順序：（標記, 路徑, `paths` 的基準目錄）。
```
新：
```
/// 所有規則檔，依載入順序：（標記, 路徑, `paths` 的基準目錄）。外部規則沒有基準目錄，帶 `paths` 時不載入。
```

5. 舊：
```
project: bool, added: &[PathBuf]) -> Vec<(&'static str, PathBuf, PathBuf)> {
```
新：
```
project: bool, added: &[PathBuf]) -> Vec<(&'static str, PathBuf, Option<PathBuf>)> {
```

6. 舊：
```
        found.extend(files.into_iter().map(|path| (tag, path, base.clone())));
```
新：
```
        found.extend(files.into_iter().map(|(path, external)| (tag, path, (!external).then(|| base.clone()))));
```

7. 舊：
```
/// 收集 `path` 之下的 `.md`。連結可以跟隨，但實際位置要在 `inside` 之內；
```
新：
```
/// 收集 `path` 之下的 `.md` 與它是否在外部。連結可以跟隨，但實際位置要在 `inside` 之內，或列在 `trustedExternalRules`；
```

8. 舊：
```
fn collect(path: &Path, inside: &Path, visited: &mut Vec<PathBuf>, files: &mut Vec<PathBuf>) {
```
新：
```
fn collect(path: &Path, inside: &Path, visited: &mut Vec<PathBuf>, files: &mut Vec<(PathBuf, bool)>) {
    if leads_to_network(path, inside) {
        tracing::debug!("rule skipped (external-unapproved): {}", path.display());
        return;
    }
```

9. 舊：
```
    if !real.starts_with(inside) {
        tracing::debug!("rule skipped (external-unapproved): {}", path.display());
        return;
    }
```
新：
```
    let external = !real.starts_with(inside);
    if external {
        if is_network(&real) || !trusted_external_rules::allows(&real) {
            tracing::debug!("rule skipped (external-unapproved): {}", path.display());
            return;
        }
        tracing::debug!("rule allowed (external-approved): {}", path.display());
    }
```

10. 舊：
```
        files.push(path.to_path_buf());
```
新：
```
        files.push((path.to_path_buf(), external));
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa182_rules.rs`（1 處，用 Edit）

1. 舊：
```
/// AC-182-14：`--add-dir` 目錄的規則要設定環境變數才載入。
```
新：
```
/// AC-182-11：外部規則要由 user 層核准；專案層的設定無效，帶 `paths` 的仍不載入。
#[test]
fn external_rules_need_user_approval() {
    for (settings, expected) in [("home/.ommd/settings.json", true), ("proj/.claude/settings.json", false)] {
        let sandbox = Sandbox::new();
        let team = sandbox.path("team");
        sandbox.write("team/plain.md", "MARK-TEAM");
        sandbox.write("team/scoped.md", &["---", "paths: '*.ts'", "---", "MARK-SCOPED"].join(&NEWLINE.to_string()));
        sandbox.write("proj/.claude/rules/p.md", "MARK-PROJECT");
        std::os::unix::fs::symlink(&team, sandbox.path("proj/.claude/rules/team")).unwrap();
        sandbox.write(settings, &serde_json::json!({"trustedExternalRules": [format!("{}/", team.display())]}).to_string());
        let prompt = format!("{RUN_MKDIR} {THEN_WRITE}{};", sandbox.path("proj/a.ts").display());
        let run = sandbox.run(&["--permission-mode", "acceptEdits", "-p", &prompt]);
        assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
        assert!(sandbox.path("proj/a.ts").exists(), "{}{}", run.stdout, run.stderr);
        let sent = sandbox.requests().concat();
        assert_eq!((sent.contains("MARK-PROJECT"), sent.contains("MARK-TEAM")), (true, expected), "{settings}");
        assert!(!sent.contains("MARK-SCOPED"));
    }
}

/// AC-182-14：`--add-dir` 目錄的規則要設定環境變數才載入。
```

## 步驟 9：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's#(實際位置必須在專案內（user 規則為 `~/.claude/rules/` 內），否則不載入。)$#$1要載入其他位置的共用規則，在 user 或 managed 設定的 `trustedExternalRules`（字串陣列）列出實際的絕對路徑；結尾加 `/` 表示整個目錄，例如 `/opt/team-rules/`。專案設定中的這個鍵沒有作用；外部規則有 `paths` 時不載入，位於 `/net`、`/Network` 的一律不載入。#' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 10：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd status --short`（應為 5 個修改，另有新檔）。
   另外執行 `perl -ne '$b=chr(92); print qq{$ARGV: $_} if index($_, $b)>=0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trusted_external_rules.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trusted_external_rules/tests.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/network.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/network/tests.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa182_rules.rs`，必須沒有輸出；有輸出就是多了跳脫字元，用 Edit 拿掉再繼續。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd commit -m 'SA-182: 以 trustedExternalRules 核准外部規則（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd show --stat HEAD`（應為 9 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-7-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
e2447d2536ee1dd54c3e7fa29c96936cc89fb700
SA-182: 以 trustedExternalRules 核准外部規則（試跑）

第 4 項原始輸出：
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd status --short
（無輸出，工作乾淨）
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-7-swe-ommd show --stat HEAD
commit e2447d2536ee1dd54c3e7fa29c96936cc89fb700
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 16:59:35 2026 +0800

    SA-182: 以 trustedExternalRules 核准外部規則（試跑）

 docs/usage.md                                      |  2 +-
 .../crates/oh-my-moda-agent/src/claude_md.rs       |  1 +
 .../oh-my-moda-agent/src/claude_md/network.rs      | 25 ++++++++++++++++
 .../src/claude_md/network/tests.rs                 | 22 +++++++++++++
 .../crates/oh-my-moda-agent/src/claude_md/rules.rs | 30 ++++++++++++-------
 .../crates/oh-my-moda-cli/tests/sa182_rules.rs     | 21 +++++++++++++
 oh-my-moda/crates/oh-my-moda-config/src/lib.rs     |  1 +
 .../src/trusted_external_rules.rs                  | 34 ++++++++++++++++++++++
 .../src/trusted_external_rules/tests.rs            | 33 +++++++++++++++++++++
 9 files changed, 158 insertions(+), 11 deletions(-)

測試：未跑測試
