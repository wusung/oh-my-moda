# SA-344（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-344（Medium）的一部分：`ommd purge` 移除資料夾信任（REQ-069 FR-069-16 (b)）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd`（分支 `SA-344-swe-ommd`，已建好）。

## 需求
- `purge <path>` 只移除 `~/.config/ommd/trusted-folders` 中路徑相同的行，上層與子目錄的行保留；`--all` 移除所有路徑行。
- 註解、空行與其他行不變；原子寫入，權限 0600；檔案是符號連結時更新目標；計畫說明移除後會回到未信任。
- 不做：背景工作階段、`~/.ommd.json`、`tool-results`。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- Edit 的舊文字可能只是一行的一部分：只換寫明的文字，不要改動同一行的其他部分或相鄰行。
- 程式碼照下文逐字抄，反斜線只照下文，不要另外加。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 11 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trust/forget.rs`
```
//! 移除信任清單的項目，供 `ommd purge` 使用（SA-344；REQ-069 FR-069-16 (b)）。

use super::line_path;
use std::path::Path;

/// 移除 `folder` 的項目（`None` 為所有路徑行）後的清單內容；沒有可移除的項目時為 `None`。
///
/// `folder` 須為實際路徑。上層與子目錄的項目、註解、空行與其他行逐位元組保留。
pub fn without_entries(text: &[u8], folder: Option<&Path>) -> Option<Vec<u8>> {
    let kept: Vec<&[u8]> = text.split_inclusive(|b| *b == b'\n').filter(|line| !is_entry(line, folder)).collect();
    let kept = kept.concat();
    (kept.len() != text.len()).then_some(kept)
}

fn is_entry(line: &[u8], folder: Option<&Path>) -> bool {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    if line.starts_with(b"#") {
        return false;
    }
    let Some(path) = line_path(line).filter(|path| path.is_absolute()) else { return false };
    match folder {
        Some(folder) => path == folder || path.canonicalize().is_ok_and(|path| path == folder),
        None => true,
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trust/forget/tests.rs`
```
use super::without_entries;
use std::path::Path;

fn without(text: &str, folder: Option<&Path>) -> Option<String> {
    without_entries(text.as_bytes(), folder).map(|kept| String::from_utf8(kept).unwrap())
}

#[test]
fn removes_only_the_same_folder() {
    let text = "# /gone/app\n/gone\n/gone/app\n\nrel/app\n/gone/app/sub\n/gone/app-2";
    let kept = "# /gone/app\n/gone\n\nrel/app\n/gone/app/sub\n/gone/app-2";
    assert_eq!(without(text, Some(Path::new("/gone/app"))).as_deref(), Some(kept));
    assert_eq!(without(kept, Some(Path::new("/gone/app"))), None);
}

#[test]
fn removes_every_path_line() {
    assert_eq!(without("# note\n/a\n\nrel\n/b", None).as_deref(), Some("# note\n\nrel\n"));
    assert_eq!(without("# note\n\nrel\n", None), None);
}

/// 經符號連結寫入的項目也是同一個資料夾。
#[cfg(unix)]
#[test]
fn resolves_symlinked_entries() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::create_dir(root.join("app")).unwrap();
    std::os::unix::fs::symlink(root.join("app"), root.join("link")).unwrap();
    let text = format!("{}\n", root.join("link").display());
    assert_eq!(without(&text, Some(&root.join("app"))).as_deref(), Some(""));
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/purge/trusted.rs`
```
//! Trust entries in `~/.config/ommd/trusted-folders` (SA-344; REQ-069 FR-069-16 (b)).

use super::PurgeItem;
use super::claude_json::replace_file;
use oh_my_moda_config::trust::{list_path, without_entries};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Which entries to remove.
#[derive(Debug, Clone)]
pub(super) enum Trust {
    /// Only the entry of this folder (a canonical path).
    Folder(PathBuf),
    All,
}

impl Trust {
    fn folder(&self) -> Option<&Path> {
        match self {
            Self::Folder(folder) => Some(folder),
            Self::All => None,
        }
    }

    /// Shown in the plan and the summary.
    fn category(&self) -> &'static str {
        match self {
            Self::Folder(_) => "trust entry; the folder becomes untrusted unless a parent folder is trusted",
            Self::All => "all trust entries; every folder becomes untrusted",
        }
    }
}

/// The item to purge, if the list has a matching entry. An unreadable list is
/// also an item, so that the summary reports the failure.
pub(super) fn item(home: &Path, trust: Trust) -> Option<PurgeItem> {
    let path = list_path(home);
    let found = match fs::read(&path) {
        Ok(text) => without_entries(&text, trust.folder()).is_some(),
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    };
    let item = PurgeItem::new(trust.category(), path);
    found.then_some(PurgeItem { trust: Some(trust), ..item })
}

/// Remove the entries from the list at `path`; a symlinked list stays a link.
pub(super) fn remove(path: &Path, trust: &Trust) -> Result<(), String> {
    let update = || {
        let target = fs::canonicalize(path)?;
        let Some(kept) = without_entries(&fs::read(&target)?, trust.folder()) else { return Ok(()) };
        #[cfg(unix)]
        let permissions = std::os::unix::fs::PermissionsExt::from_mode(0o600);
        #[cfg(not(unix))]
        let permissions = fs::metadata(&target)?.permissions();
        replace_file(&target, &kept, permissions)
    };
    update().map_err(|e: io::Error| format!("failed to update {}: {e}", path.display()))
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trust.rs`（1 處，用 Edit）

1. 舊：
```
mod git_root;
mod session;
```
新：
```
mod forget;
mod git_root;
mod session;
pub use forget::without_entries;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/purge/claude_json.rs`（1 處，用 Edit）

1. 舊：
```
fn replace_file(target
```
新：
```
pub(super) fn replace_file(target
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/purge/sessions.rs`（1 處，用 Edit）

1. 舊：
```
path: dir.join(id), files }
```
新：
```
path: dir.join(id), files, trust: None }
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/purge/notes.rs`（1 處，用 Edit）

1. 舊：
```
        println!("Not deleted: trusted folders in ~/.config/ommd/trusted-folders.");
```
新：整行刪除，不留空行。

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`（8 處，用 Edit）

1. 舊：
```
their plan files, and its entry in `~/.claude.json`. Supports `--all`,
//! `--dry-run`, `-i/--interactive`, `-y/--yes`.
```
新：
```
their plan files, its entry in `~/.claude.json` and its trust entry. Supports
//! `--all`, `--dry-run`, `-i/--interactive`, `-y/--yes`.
```

2. 舊：
```
mod sessions;
```
新：
```
mod sessions;
mod trusted;
```

3. 舊：
```
use std::path::{Path, PathBuf};
```
新：
```
use std::path::{Path, PathBuf};
use trusted::Trust;
```

4. 舊：
```
    files: Vec<PathBuf>,
}
```
新：
```
    files: Vec<PathBuf>,
    /// Set if only these lines of the trust list at `path` are removed.
    trust: Option<Trust>,
}
```

5. 舊：
```
Self { category, path, files: Vec::new() }
```
新：
```
Self { category, path, files: Vec::new(), trust: None }
```

6. 舊：
```
        if self.files.is_empty() { delete_path
```
新：
```
        if let Some(trust) = &self.trust {
            return trusted::remove(&self.path, trust);
        }
        if self.files.is_empty() { delete_path
```

7. 舊：
```
        all_items.push(PurgeItem::new(ENTRY_CATEGORY, claude_json_path.clone()));
    }
```
新：
```
        all_items.push(PurgeItem::new(ENTRY_CATEGORY, claude_json_path.clone()));
    }
    all_items.extend(trusted::item(home, Trust::Folder(abs.clone())));
```

8. 舊：
```
    project_data_items.extend(session_groups);
```
新：
```
    project_data_items.extend(session_groups);
    project_data_items.extend(trusted::item(home, Trust::All).map(|item| ("all projects".to_string(), vec![item])));
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa089_purge_sessions.rs`（3 處，用 Edit）

1. 舊：
```
            sb.write("home/.config/ommd/trusted-folders", &format!("# {MARKER}\n{}\n", app.display())),
```
新：整行刪除，不留空行。

2. 舊：
```
for place in ["~/.ommd.json", "~/.config/ommd/trusted-folders", "~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
```
新：
```
for place in ["~/.ommd.json", "~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
```

3. 舊：
```
// D-170：`--all -i` 對每個條目各問一次，只移除答 y 的。
```
新：
```
// SA-344（FR-069-16 (b)、AC-069-17）：只移除該專案的信任，其他行不變；符號連結更新目標。
#[test]
fn trust_entries_are_removed() {
    use std::os::unix::fs::PermissionsExt;
    let sb = Sandbox::new();
    let [parent, app, sub, app2] = [".", "app", "app/sub", "app-2"].map(|rel| sb.path(rel).canonicalize().unwrap());
    let others = format!("# note\n{}\n\n{}\n{}\n", text(&parent), text(&sub), text(&app2));
    let list = sb.write("dotfiles/trusted", &format!("{others}{}\n", text(&app)));
    fs::set_permissions(&list, fs::Permissions::from_mode(0o644)).unwrap();
    let link = sb.path("home/.config/ommd/trusted-folders");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&list, &link).unwrap();
    let before = fs::read(&list).unwrap();

    let out = sb.purge(&[text(&app), "--dry-run"], "");
    assert!(out.contains(text(&link)) && out.contains("becomes untrusted"), "{out}");
    sb.purge(&[text(&app), "-i"], "n\n");
    assert_eq!(fs::read(&list).unwrap(), before, "預覽與拒絕都不動檔案");

    sb.purge(&[text(&app), "-y"], "");
    assert_eq!(fs::read_to_string(&list).unwrap(), others);
    assert_eq!(fs::metadata(&list).unwrap().permissions().mode() & 0o777, 0o600);
    assert!(sb.purge(&[text(&app), "-y"], "").contains("No purgeable data"));

    sb.purge(&["--all", "-y"], "");
    assert_eq!(fs::read_to_string(&list).unwrap(), "# note\n\n");
    assert!(link.is_symlink());
}

// D-170：`--all -i` 對每個條目各問一次，只移除答 y 的。
```

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d155_subcommand_typeahead.rs`（1 處，用 Edit）

1. 舊：
```
for place in ["~/.ommd.json", "~/.config/ommd/trusted-folders", "~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
```
新：
```
for place in ["~/.ommd.json", "~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
```

## 步驟 11：usage
用 Bash 依序執行下列兩個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -ni -e 'print unless /ommd.trusted-folders. [|] 信任的資料夾 [|]/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/docs/usage.md
perl -pi -e 's/^(- .ommd purge --all -i. 會對 .*D-170）。)$/$1\n- 移除該專案在 `~\/.config\/ommd\/trusted-folders` 的信任，之後會重新詢問，除非上層資料夾仍在清單內；`--all` 移除全部信任。註解與其他行不變（SA-344）。/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd diff --stat docs/usage.md`，應為 1 行新增、1 行刪除。

## 步驟 12：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd status --short`（應為 8 個修改，另有 `trusted.rs`、`forget.rs`、`forget/`）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd commit -m 'SA-344: ommd purge 移除資料夾信任（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd show --stat HEAD`（應為 11 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-344-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit bfbe72b271b23c8b75b0363aa3e18c62eae24d38
git status --short：無輸出（已乾淨）
git show --stat HEAD：11 個檔（docs/usage.md、purge.rs、claude_json.rs、notes.rs、sessions.rs、trusted.rs、d155_subcommand_typeahead.rs、sa089_purge_sessions.rs、trust.rs、forget.rs、forget/tests.rs）
未跑測試

## 退回修正 1
原因：`forget.rs` 與 `forget/tests.rs` 的換行跳脫多寫了一個反斜線，無法編譯；usage 的路徑少了一個點。規則同上，所有指令用 Bash tool 實際執行。
1. 用 Bash 依序執行下列三個指令（逐字照抄，指令中沒有反斜線）：
```
perl -pi -e '$b=chr(92); $d=$b.$b."n"; while(($i=index($_,$d))>=0){substr($_,$i,1)=""}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trust/forget.rs
perl -pi -e '$b=chr(92); $d=$b.$b."n"; while(($i=index($_,$d))>=0){substr($_,$i,1)=""}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/trust/forget/tests.rs
perl -pi -e 's#~/config/ommd/trusted#~/.config/ommd/trusted#' /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd/docs/usage.md
```
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd commit -am 'SA-344: 修正換行跳脫與 usage 路徑（試跑）'`
3. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd show --stat HEAD`（應為 3 個檔）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-344-swe-ommd status --short`（必須沒有輸出）。

### 退回修正 1 Reply
commit d819d3ea8abe5bc84e7e4b4a48634c2586d67f9c
git show --stat HEAD：3 個檔（docs/usage.md、forget.rs、forget/tests.rs）
git status --short：無輸出
4. **呼叫 Edit tool** 把上面的 `REPLY-PENDING-1` 換成新的 commit hash。
