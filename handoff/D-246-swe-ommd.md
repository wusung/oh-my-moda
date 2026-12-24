# D-246（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-246（Medium）：`ommd keybindings` 與 `ommd vim` 說明設定尚未對輸入生效。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd`（分支 `D-246-swe-ommd`，已建好）。

## 需求
- `ommd keybindings` 與 `/keybindings` 註明綁定尚未生效，不再顯示 `changes apply without restart`；仍檢查設定檔並列出警告。
- `ommd vim --enable`、`--disable` 只說明設定方式，不宣稱已改變會話。
- `ommd vim` 顯示設定的模式，並註明尚未生效。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d246_inactive_input_settings.rs`
```
//! D-246：`ommd keybindings` 與 `ommd vim` 說明設定尚未對輸入生效。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::Sandbox;
use serde_json::json;

fn stdout(sandbox: &Sandbox, args: &[&str]) -> String {
    let out = sandbox.cli(args);
    assert!(out.status.success(), "{args:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn keybindings_are_checked_but_not_applied() {
    let sandbox = Sandbox::without_servers();
    let text = stdout(&sandbox, &["keybindings"]);
    assert!(text.contains("not applied to the input line yet") && !text.contains("without restart"), "{text}");
    sandbox.put("home/.claude/keybindings.json", json!({"bindings": [{"context": "Chat", "bindings": {"ctrl+c": "chat:submit"}}]}));
    let text = stdout(&sandbox, &["keybindings"]);
    assert!(text.contains("reserved"), "仍須檢查設定檔：{text}");
}

#[test]
fn vim_switches_only_explain_the_setting() {
    let sandbox = Sandbox::without_servers();
    for (flag, mode) in [("--enable", "vim"), ("--disable", "default")] {
        let text = stdout(&sandbox, &["vim", flag]);
        assert!(text.contains("尚未") && text.contains("~/.ommd/settings.json"), "{text}");
        assert!(text.contains(&json!({"vim": {"editorMode": mode}}).to_string()), "{text}");
        assert!(!text.contains("已啟用") && !text.contains("已停用"), "{text}");
    }
}

#[test]
fn vim_status_shows_the_configured_mode() {
    let sandbox = Sandbox::without_servers();
    assert!(stdout(&sandbox, &["vim"]).contains("設定的編輯模式：default"));
    sandbox.put("home/.ommd/settings.json", json!({"vim": {"editorMode": "vim"}}));
    let text = stdout(&sandbox, &["vim"]);
    assert!(text.contains("設定的編輯模式：vim") && text.contains("尚未"), "{text}");
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/keybindings/file.rs`（1 處，用 Edit）

1. 舊：
```
effective binding(s); changes apply without restart
```
新：
```
recognized binding(s); not applied to the input line yet (SA-098)
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/vim.rs`（4 處，用 Edit）

1. 舊：
```
//! 顯示 `vim.editor_mode` 與 `vim_insert_mode_remaps` 的有效設定，並支援
//! `--enable`/`--disable` 切換會話內編輯模式（持久化請寫 settings.json 的
//! `vim.editor_mode = "vim"`）。純讀取設定與純函式規則比對，可被單元測試
//! 驗證；不改動磁碟檔案，不攔截任何按鍵。
```
新：
```
//! 顯示 `vim.editorMode` 與 `vim.vimInsertModeRemaps` 的有效設定；`--enable`／`--disable`
//! 只說明設定方式（FR-077-11）。不改動磁碟檔案。編輯引擎尚未接上輸入列（SA-097），
//! 接上之前一律註明設定不生效（D-246）。
```

2. 舊：
```
    /// 啟用 Vim 編輯模式（僅本會話有效；持久化請寫 settings.json 的 vim.editor_mode = "vim"）。
```
新：
```
    /// 說明如何在設定檔啟用 Vim 編輯模式；不改變會話或設定檔。
```

3. 舊：
```
    /// 停用 Vim 編輯模式並輸出停用訊息（回到預設編輯器行為）。
```
新：
```
    /// 說明如何在設定檔停用 Vim 編輯模式；不改變會話或設定檔。
```

4. 舊：
```
    let settings = load_vim_settings();
    let mut status = vim_status(&settings);
    if args.enable {
        status.editor_mode = EditorMode::Vim;
        println!("Vim 編輯模式已啟用（本會話）：INSERT/NORMAL/VISUAL 三模式編輯生效。");
    } else if args.disable {
        status.editor_mode = EditorMode::Default;
        println!("Vim 編輯模式已停用（本會話）：回到預設編輯器行為。");
    } else {
        match status.editor_mode {
            EditorMode::Vim => println!("Vim 編輯模式：已啟用"),
            EditorMode::Default => println!("Vim 編輯模式：已停用"),
        }
```
新：
```
    println!("Vim 編輯模式尚未對輸入列生效（SA-097）：目前只能檢查設定，按鍵行為不變。");
    if args.enable || args.disable {
        let mode = if args.enable { "vim" } else { "default" };
        println!("這個命令不會改變會話或設定檔。請在 ~/.ommd/settings.json 設定：");
        println!("{}", serde_json::json!({"vim": {"editorMode": mode}}));
    } else {
        let status = vim_status(&load_vim_settings());
        match status.editor_mode {
            EditorMode::Vim => println!("設定的編輯模式：vim"),
            EditorMode::Default => println!("設定的編輯模式：default"),
        }
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// Vim 編輯模式狀態查詢與會話內切換（REQ-077）。
```
新：
```
    /// 查詢 Vim 編輯模式的設定（REQ-077）；尚未對輸入列生效。
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{`ommd keybindings` 只能檢查設定檔；即使顯示綁定有效或不需重啟即生效，輸入列仍使用預設按鍵。}{`ommd keybindings` 只能檢查設定檔，輸入列仍使用預設按鍵。v0.11.0 起（尚未出版）命令會註明尚未生效；更早的版本會顯示不需重啟即生效，請忽略（D-246）。}; s{或使用 `ommd vim` 後，輸入列的按鍵行為不變。}{後，輸入列的按鍵行為不變。v0.11.0 起（尚未出版），`ommd vim --enable`、`--disable` 只說明設定方式；更早的版本顯示已啟用，但沒有作用（D-246）。}' /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd diff --stat docs/usage.md`，應為 4 行修改（2 新增、2 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd commit -m 'D-246: keybindings 與 vim 命令說明設定尚未生效（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-246-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 80f8400bc64979c434f7bf1c2c329f9b87614cad

第 4 項原始輸出：
- `git status --short`：無輸出（工作樹乾淨）
- `git show --stat HEAD`：5 個檔（docs/usage.md、args.rs、vim.rs、d246_inactive_input_settings.rs、file.rs），62 insertions, 20 deletions

測試：未跑測試
