# D-090（只做第 1 項）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-22
**Task:** D-090（defect，Low，v0.10.0）第 (1) 項：`/statusline <多字描述>` 只取第一個字。第 (2) 項（增刪行數）不在本單。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-ommd`（分支 `D-090-swe-ommd`，從 main ac4b55520 開，已建好）。

## 背景（OMMD-WATCH 以 main ac4b55520 讀碼核對）
路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/` 之下。
- `slash_commands.rs`：`handle_slash_command` 以 `split_whitespace()` 切成 `parts`；`handle_statusline`（:565）用 `parts.get(1).copied()` 判斷，所以 `/statusline show git branch` 只寫入 `show`。
- 同檔 :8 已有 `use oh_my_moda_config::settings::statusline;`，新模組**不能**取名 `statusline`，否則重名。

## 修正範圍
1. 新檔 `slash_commands/statusline_args.rs`：純函式，只解析參數，不讀寫任何檔案。
   - 列舉 `StatuslineAction`：`Show`、`Remove`、`Set(String)`，derive `Debug, PartialEq, Eq`。
   - 函式 `parse(parts: &[&str]) -> StatuslineAction`（`parts[0]` 是 `/statusline`）：
     - 沒有參數 → `Show`
     - 只有一個字，且是 `delete`／`clear`／`remove` → `Remove`
     - 其他 → `Set`，內容為 `parts[1..]` 以單一空格串接的全文（例：`delete old branch info` 是描述，不是移除）
2. `slash_commands.rs`：宣告新模組（比照同檔既有 `mod login;` 的寫法與位置），`handle_statusline` 改為對 `parse(&parts)` 的結果 match；三個分支的讀寫邏輯與回應文字不變。更新函式註解。
3. 測試放新檔 `slash_commands/statusline_args/tests.rs`，`statusline_args.rs` 內只加 `#[cfg(test)] mod tests;`。

## 驗收條件（都要有測試）
1. `["/statusline"]` → `Show`
2. `["/statusline", "delete"]`、`clear`、`remove` 各自 → `Remove`
3. `["/statusline", "show", "git", "branch"]` → `Set("show git branch")`
4. `["/statusline", "delete", "old", "branch", "info"]` → `Set("delete old branch info")`
5. commit 只含上述三個檔。

## Steps
1. Read `slash_commands.rs` 1-60 行與 555-590 行。
2. 依修正範圍改檔。
3. commit 前逐項自查型別：傳入的是 `&[&str]`、`Set` 內是 `String`、測試比較的兩邊型別相同、列舉與函式的可見性讓 `slash_commands.rs` 用得到（`pub(super)`）、沒有未使用的 import。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-ommd add oh-my-moda/crates/oh-my-moda-agent/src && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-ommd commit -m "D-090: /statusline 多字描述完整寫入（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-ommd show --stat HEAD` 確認只有三個檔。
6. 用 Edit 把本檔最後一行 `REPLY-PENDING-D090` 換成：commit hash、lint 末行、Step 3 自查結果、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend、不搬移既有檔案。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

Commit：9927123371c3f745f2c4da8685567ce0c236863f
Lint 末行：MODULE-LINT OK 523
Step 3 自查：傳入 `&[&str]`；`Set` 內為 `String`；測試兩邊型別皆為 `StatuslineAction`；`StatuslineAction` 與 `parse` 均為 `pub(super)`，`slash_commands.rs` 可存取；無未使用 import。
未完成步驟與原因：無。全部步驟（1-6）均已完成；不 push、不 cargo、不開 PR（試跑，依交接單規定）。

## 退回修正 1（OMMD-WATCH，2026-12-22）

代跑 `cargo check -p oh-my-moda-agent --tests` 對 992712337 失敗（rc=101，6 個錯誤，兩個原因）：

```
error[E0433]: cannot find type `StatuslineAction` in this scope
   --> crates/oh-my-moda-agent/src/slash_commands.rs:570:13（577、582 同）
help: consider importing this enum
  1 + use crate::slash_commands::statusline_args::StatuslineAction;

error[E0308]: mismatched types
  --> crates/oh-my-moda-agent/src/slash_commands/statusline_args.rs:25:52（63、73 同）
25 |             if parts.len() == 2 && matches!(first, "delete" | "clear" | "remove") =>
   |                                             -----  ^^^^^^^^ expected `&&str`, found `&str`
help: consider dereferencing: matches!(*first, "delete" | "clear" | "remove")
```

只做以下三處，其他不動（程式碼路徑同「背景」所列的 src 目錄）：
1. `slash_commands.rs`：在檔首 use 區加 `use self::statusline_args::StatuslineAction;`。
2. `slash_commands/statusline_args.rs`：`matches!(first, …)` 改為 `matches!(*first, …)`。
3. `slash_commands/statusline_args/tests.rs`：刪除 `set_preserves_internal_spaces`（與 `multi_word_set_joins_with_single_space` 重複，且名稱與內容不符），改為測試單一非關鍵字：`parse(&["/statusline", "branch"])` → `Set("branch".to_string())`，函式名 `single_word_description_is_set`。

完成後重跑 Step 4 的 lint，末行 OK 才 commit（新 commit，不 amend，訊息 `D-090: 修正編譯錯誤（試跑）`），再用 Edit 把下一行換成新 commit hash 與 lint 末行。一樣不跑 cargo。

REPLY-PENDING-D090-FIX1（待 swe-ommd 填寫）

Commit：f2e0dbc62883dc2e75f10dbe060fd92d026b3d83
Lint 末行：MODULE-LINT OK 523
三處修正：1）slash_commands.rs 加 `use self::statusline_args::StatuslineAction;`；2）statusline_args.rs `matches!(first, …)` 改為 `matches!(*first, …)`；3）tests.rs 刪除 `set_preserves_internal_spaces`，改為 `single_word_description_is_set` 測試 `parse(&["/statusline", "branch"])` → `Set("branch")`。新 commit（非 amend），未 push、未 cargo、不開 PR。
