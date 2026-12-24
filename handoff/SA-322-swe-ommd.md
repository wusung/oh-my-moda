# SA-322（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-322 第一步：單一斜線規則是否疑似絕對路徑的判準（REQ-298 FR-298-12 判準，AC-298-44）。只做判斷函式與測試；不接警告、不接舊比對、不做來源分類。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd`（分支 `SA-322-swe-ommd`，已建好）。

## 需求
- 規則開頭到第一個萬用字元所在層之前的各層，是判準的依據。
- 根目錄至少一層存在即疑似：適用 managed、命令列與會話中新增的 deny、ask（strict）。
- 其他來源：根目錄的連續存在層數多於起點才疑似。
- 查詢失敗視為不存在；只看檔案系統，不快取。
- 不做：規則來源的傳遞、警告、舊比對、啟動時的一次判定。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/path_rules/suspicious.rs`
```
//! SA-322（REQ-298 FR-298-12 判準）：單一斜線規則是否疑似絕對路徑。
//! 只做判斷；警告、舊比對與啟動時的一次判定由呼叫端負責。

use std::path::{Path, PathBuf};

/// 規則路徑中，第一個萬用字元所在層之前的各層（`/lib/**` 得到 `lib`）。
fn fixed_layers(pattern: &str) -> Vec<&str> {
    pattern
        .strip_prefix('/')
        .unwrap_or(pattern)
        .split('/')
        .filter(|layer| !layer.is_empty())
        .take_while(|layer| !layer.contains(['*', '?', '[']))
        .collect()
}

/// 從 `base` 起算，連續存在的層數；遇到不存在的層就停止。查詢失敗視為不存在。
fn present_layers(layers: &[&str], base: &Path) -> usize {
    let mut current = PathBuf::from(base);
    let mut count = 0;
    for layer in layers {
        current.push(layer);
        if !current.exists() {
            break;
        }
        count += 1;
    }
    count
}

/// `pattern` 是單一斜線開頭的規則路徑；`root` 為檔案系統根目錄，`start` 為規則起點。
/// `strict` 為 managed、命令列與會話中新增的 deny、ask：根目錄至少一層存在即疑似。
/// 其他來源：根目錄的層數多於起點才疑似。
pub fn is_suspicious(pattern: &str, start: &Path, root: &Path, strict: bool) -> bool {
    let layers = fixed_layers(pattern);
    let at_root = present_layers(&layers, root);
    if strict {
        return at_root > 0;
    }
    at_root > present_layers(&layers, start)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/path_rules/suspicious/tests.rs`
```
use super::is_suspicious;
use std::fs;
use std::path::Path;

fn make_dirs(root: &Path, names: &[&str]) {
    for name in names {
        fs::create_dir_all(root.join(name)).unwrap();
    }
}

/// 回傳（非嚴格, 嚴格）。`system` 是根目錄下存在的層，`project` 是起點下存在的層。
fn check(pattern: &str, system: &[&str], project: &[&str]) -> (bool, bool) {
    let root = tempfile::tempdir().unwrap();
    let start = tempfile::tempdir().unwrap();
    make_dirs(root.path(), system);
    make_dirs(start.path(), project);
    (is_suspicious(pattern, start.path(), root.path(), false), is_suspicious(pattern, start.path(), root.path(), true))
}

#[test]
fn a_layer_only_at_the_root_is_suspicious() {
    assert_eq!(check("/lib/**", &["lib"], &[]), (true, true));
    assert_eq!(check("/lib/**", &["lib"], &["lib"]), (false, true));
    assert_eq!(check("/lib/**", &[], &["lib"]), (false, false));
    assert_eq!(check("/src/**", &[], &["src"]), (false, false));
}

#[test]
fn a_wildcard_in_the_first_layer_means_no_layers() {
    for pattern in ["/**", "/*.txt", "/**/secret.txt", "/"] {
        assert_eq!(check(pattern, &["lib", "**"], &[]), (false, false), "{pattern}");
    }
}

#[test]
fn more_layers_at_the_root_than_at_the_start_is_suspicious() {
    assert_eq!(check("/a/b/c", &["a/b"], &["a"]), (true, true));
    assert_eq!(check("/home/u/p/secret.txt", &["home/u/p"], &[]), (true, true));
    assert_eq!(check("/home/u/p/secret.txt", &["home/u/p"], &["home/u/p"]), (false, true));
    // 嚴格來源只看根目錄；起點較深時非嚴格不疑似。
    assert_eq!(check("/a/b", &["a"], &["a/b"]), (false, true));
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/path_rules.rs`（2 處，用 Edit）

1. 舊：
```
mod restrictions;
```
新：
```
mod restrictions;
mod suspicious;
```

2. 舊：
```
pub use restrictions::{has_unclear_read_rule, is_read_rule, CommandUse, Restrictions};
```
新：
```
pub use restrictions::{has_unclear_read_rule, is_read_rule, CommandUse, Restrictions};
pub use suspicious::is_suspicious;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd commit -m 'SA-322: 單一斜線規則的疑似絕對路徑判準（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-322-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-322-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
REPLY-PENDING
