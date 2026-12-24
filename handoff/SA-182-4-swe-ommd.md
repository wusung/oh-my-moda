# SA-182-4（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第四步：以 Bash 讀取單一檔案時也載入相符的規則（REQ-182 FR-182-04 的 1～8）。接續 SA-182-3-swe-ommd 的 cfe3c3640。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd`（分支 `SA-182-4-swe-ommd`，已建好）。

## 需求
- `cat`、`head`、`tail`、`less`、`more`、`bat`、`sed -n` 讀取單一且存在的檔案時，視同讀取該檔案。
- 含管線、串接、重導向、命令替換、沒加引號的萬用字元、環境變數前綴，或不只一個檔案時不算。
- 每次判定在除錯記錄寫一行，不含命令內容。
- 不做：`claudeMdExcludes`、`trustedExternalRules`、`--add-dir`。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/bash_read.rs`
```
//! SA-182（REQ-182 FR-182-04 的 1～8）：哪些 Bash 命令等同讀取一個檔案。
//! 只認白名單內的簡單命令，寧可漏掉也不誤判；放寬要先改條文。

use serde_json::Value;
use std::path::{Path, PathBuf};

const READERS: [&str; 7] = ["bat", "cat", "head", "less", "more", "sed", "tail"];

/// 反斜線與單引號。
const ESCAPE: char = 92u8 as char;
const SINGLE: char = 39u8 as char;

/// `bash` 呼叫讀取的檔案；執行前呼叫，檔案必須已存在。
pub(super) fn file(tool: &str, args: &Value, cwd: &Path) -> Option<PathBuf> {
    let command = args.get("command").and_then(Value::as_str).filter(|_| tool == "bash")?;
    let found = operand(command).map(|name| cwd.join(name)).and_then(|path| if path.is_file() { Ok(path) } else { Err("not-a-file") });
    match &found {
        Ok(path) => tracing::debug!("bash-read-match {}", path.display()),
        Err(reason) => tracing::debug!("bash-read-nomatch {reason}"),
    }
    found.ok()
}

/// 唯一的檔案引數，或不計入的原因。
fn operand(command: &str) -> Result<String, &'static str> {
    let mut words = words(command.trim()).ok_or("not-a-simple-command")?.into_iter();
    let program = words.next().unwrap_or_default();
    let name = program.rsplit('/').next().unwrap_or_default();
    if program.contains('=') || !READERS.contains(&name) {
        return Err("not-a-reader");
    }
    let mut args: Vec<String> = words.collect();
    if name == "sed" {
        drop_sed_script(&mut args)?;
    }
    let mut files = args.into_iter().filter(|arg| !is_option(arg));
    match (files.next(), files.next()) {
        (Some(file), None) => Ok(file),
        _ => Err("not-one-file"),
    }
}

fn is_option(word: &str) -> bool {
    word.len() > 1 && word.starts_with('-')
}

/// `sed` 必須有 `-n` 且不改檔案；`-n` 之後第一個不是選項的字是腳本。
fn drop_sed_script(args: &mut Vec<String>) -> Result<(), &'static str> {
    let edits = |arg: &String| arg.starts_with("--in-place") || (is_option(arg) && !arg.starts_with("--") && arg.contains('i'));
    let quiet = args.iter().position(|arg| arg == "-n").filter(|_| !args.iter().any(edits)).ok_or("sed-not-read-only")?;
    let script = args[quiet..].iter().position(|arg| !is_option(arg)).ok_or("not-one-file")?;
    args.remove(quiet + script);
    Ok(())
}

/// 切成字並去掉引號與註解。含管線、串接、重導向、換行、命令替換或沒加引號的萬用字元時為 `None`；
/// 除了萬用字元，這些字元在引號內也不接受。
fn words(command: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        if quote.is_none() && word.is_none() && c == '#' {
            break;
        }
        if matches!(c, '|' | '&' | ';' | '<' | '>' | '`') || c == 10u8 as char || (c == '$' && chars.peek() == Some(&'(')) {
            return None;
        }
        match quote {
            Some(open) if c == open => quote = None,
            Some('"') if c == ESCAPE && matches!(chars.peek(), Some('"' | '$' | &ESCAPE)) => word.get_or_insert_default().push(chars.next()?),
            Some(_) => word.get_or_insert_default().push(c),
            None if c == '"' || c == SINGLE => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            None if c.is_whitespace() => words.extend(word.take()),
            None if matches!(c, '*' | '?' | '[') => return None,
            None => word.get_or_insert_default().push(if c == ESCAPE { chars.next()? } else { c }),
        }
    }
    words.extend(word);
    quote.is_none().then_some(words)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/bash_read/tests.rs`
```
use super::*;
use serde_json::json;

const NEWLINE: char = 10u8 as char;

#[test]
fn simple_readers_name_one_file() {
    for command in [
        "cat a.ts",
        "/bin/cat a.ts",
        "./cat 'a.ts'",
        "head -n5 a.ts # 註解 | x",
        "tail -f a.ts",
        "less a.ts",
        "more a.ts",
        "bat --plain a.ts",
        "sed -n '1,20p' a.ts",
        "sed -E -n -e 1p a.ts",
        "  cat a.ts  ",
    ] {
        assert_eq!(operand(command), Ok("a.ts".to_string()), "{command}");
    }
    assert_eq!(operand("cat 'a b*.ts'"), Ok("a b*.ts".to_string()));
    assert_eq!(operand(&format!("cat a{ESCAPE} b.ts")), Ok("a b.ts".to_string()));
}

#[test]
fn everything_else_is_ignored() {
    let two_lines = format!("cat a.ts{NEWLINE}rm a.ts");
    for command in [
        "",
        "cat",
        "cat a.ts b.ts",
        "head -n 5 a.ts",
        "cat a.ts > x",
        "cat a.ts | grep x",
        "cat a.ts && rm a.ts",
        "cat a.ts; ls",
        "cat a.ts &",
        "cat < a.ts",
        "cat $(ls x)",
        "cat `ls x`",
        "cat *.ts",
        "cat a?.ts",
        "cat [a].ts",
        "cat 'a.ts",
        "FOO=bar cat a.ts",
        "FOO=/bin/cat a.ts",
        "sed -i s/a/b/ a.ts",
        "sed -n -i 1p a.ts",
        "sed -ni 1p a.ts",
        "sed -n --in-place=x 1p a.ts",
        "sed s/a/b/p a.ts",
        "sed -n 1p",
        "grep x a.ts",
        two_lines.as_str(),
    ] {
        assert!(operand(command).is_err(), "{command}");
    }
}

#[test]
fn the_file_must_exist() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.ts"), "").unwrap();
    let read = |tool: &str, command: &str| file(tool, &json!({"command": command}), dir.path());
    assert_eq!(read("bash", "cat a.ts"), Some(dir.path().join("a.ts")));
    assert_eq!(read("bash", "cat b.ts"), None);
    assert_eq!(read("bash", "cat ."), None);
    assert_eq!(read("read", "cat a.ts"), None);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（1 處，用 Edit）

1. 舊：
```
mod auto_gate;
```
新：
```
mod auto_gate;
mod bash_read;
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/scoped_rules.rs`（4 處，用 Edit）

1. 舊：
```
//! SA-182（REQ-182 FR-182-04、11）：Read、Write、Edit 存取到相符的檔案後，載入帶 `paths` 的規則。
```
新：
```
//! SA-182（REQ-182 FR-182-04、11）：存取到相符的檔案後，載入帶 `paths` 的規則。
```

2. 舊：
```
use oh_my_moda_model::traits::Generation;
```
新：
```
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::path::PathBuf;
```

3. 舊：
```
    /// 記下成功讀寫的檔案；搜尋不算。
    pub(super) fn note_touched(&mut self, target: Option<&FileTarget>, failed: bool) {
        if let Some(access) = target.map(FileTarget::access).filter(|access| !failed && access.kind != AccessKind::Search) {
            self.touched_files.push(access.path.to_path_buf());
        }
    }
```
新：
```
    /// 這次呼叫會讀寫的檔案，執行前判定；搜尋不算。
    pub(super) fn touches(tool: &str, args: &Value, target: Option<&FileTarget>) -> Option<PathBuf> {
        match target.map(FileTarget::access) {
            Some(access) => (access.kind != AccessKind::Search).then(|| access.path.to_path_buf()),
            None => bash_read::file(tool, args, &cwd_and_home().0),
        }
    }
```

4. 舊：
```
use super::AgenticLoop;
```
新：
```
use super::{bash_read, AgenticLoop};
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs`（2 處，用 Edit）

1. 舊：
```
            // 執行前讀取原內容，供成功後顯示差異（REQ-315 FR-315-09）
```
新：
```
            let touched = Self::touches(&tool_call.name, &merged_args, target.as_ref());
            // 執行前讀取原內容，供成功後顯示差異（REQ-315 FR-315-09）
```

2. 舊：
```
            self.note_touched(target.as_ref(), is_error);
```
新：
```
            self.touched_files.extend(touched.filter(|_| !is_error));
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's#；用 Bash 存取檔案不會載入。#。用 `cat`、`head`、`tail`、`less`、`more`、`bat` 或 `sed -n` 讀取單一檔案也算，但命令不能有管線、重導向或沒加引號的萬用字元，選項與它的值要連著寫（例如 `head -n5`）。#' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd commit -m 'SA-182: 以 Bash 讀取單一檔案時也載入相符的規則（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-4-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-4-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
b044ab50c

第 4 項輸出：
git status --short：無輸出（工作目錄乾淨）
git show --stat HEAD：6 個檔（docs/usage.md、loop_.rs、bash_read.rs、bash_read/tests.rs、scoped_rules.rs、tool_call.rs），172 insertions(+)，8 deletions(-)

未跑測試
