**Task ID:** D-135
**PR:** #696 https://github.com/wusung/oh-my-moda/pull/696
**分支：** D-135-swe-20262304
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304
**Head：** 613abe19dd8f119d02af2628258424a160704f07
**標題：** D-135: 寫入受保護路徑與刪除關鍵路徑必須核准
**開立：** task_pr.py 2026-12-23 12:14:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-135
**分支：** D-135-swe-20262304
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304
**派工單：** handoff/D-135-swe-20262304.md

## 改了什麼

寫入受保護路徑（`.git`、`.claude`、`.bashrc` 等）或刪除關鍵路徑（`/`、家目錄、工作目錄等）時：

| 模式 | 結果 |
|---|---|
| default、acceptEdits（含 accept） | 詢問；`-p` 拒絕 |
| dontAsk | 拒絕 |
| plan、auto、bypassPermissions | 不變（屬 D-133、D-136） |

allow 規則與 `accept-program` 不能代替核准；deny、ask 仍優先。修改前，`decide()` 命中 allow 就放行，不看目標是什麼。

- `config/src/permission/protected*`：判定函式與清單，不含模式；`decide()` 在 deny、ask 之後、allow 之前套用。
- `config/src/bash_script*`：把複合命令、子 shell、heredoc、重新導向拆成各段命令。既有的 `command_programs` 不處理引號與子 shell，無法重用。
- `agent/src/loop_/protected_paths*`、`cli/src/setup.rs`：提供計畫檔、scratchpad、記憶目錄的例外，以及啟動參數指定的額外受保護路徑。scratchpad 免詢問不再蓋過這項判定。
- `fs_command.rs`、`command_path.rs`（#684 審查的兩點）：有 `POSIXLY_CORRECT` 時不自動放行；尋找命令時以目前使用者的實際權限判斷可否執行。
- `path_rules/protected.rs` 的清單移到 `permission/protected/names.rs`，與 D-148 共用。
- `docs/usage.md`：新增 D-135 一節，含已知限制（`sh -c`、`eval`、`xargs`、`find -delete`、程式自行寫檔等）。

## Commit

```
613abe19d D-135: 併入 main（只有文件與驗收腳本）
93ee316ec D-135: 併入 main
26dec70a7 D-135: 寫入受保護路徑與刪除關鍵路徑必須核准
```

## 測試

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`（`93ee316ec` 的內容）：2935 passed、0 failed、4 ignored。之後併入的 main 沒有 Rust 變動。
- `module_lint.py`：`MODULE-LINT OK 714`。
- 新增整合測試 `d135_protected_paths`（5 項，含 pty）；修正前 4 項失敗，修正後全過。

## 驗收條件

AC-153-12；清單逐項單測；plan、auto、bypassPermissions 結果不變；例外與假冒例外的反例；D-134、D-140、D-148、D-164 既有測試通過且斷言不刪減。

與派工單不同的做法及理由，見派工單 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
