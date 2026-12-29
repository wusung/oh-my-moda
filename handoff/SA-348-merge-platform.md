**Task ID:** SA-348
**PR:** #969 https://github.com/wusung/oh-my-moda/pull/969
**分支：** SA-348-swe-20262611
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262611
**Head：** 08e26e75a5779678b78de35a17d727deda44e964
**標題：** Stop hook 的腳本遺失時不擋下（批次 4）
**開立：** task_pr.py 2026-12-29 16:01:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-348（REQ-311 批次 4，FR-311-14）：Stop hook 的腳本檔不存在時只警告、不擋下。

## 內容
- `crates/oh-my-moda-hooks/src/hook.rs`：`HookOutcome::Exit2` 增加 `stdout: String` 欄位；`run_hook_command` 填入。`run_stop` 的 `Exit2` 分支：透過新增的 `is_missing_script` 判定為腳本遺失時，印 `warning: Stop hook failed (...)` 並繼續下一個 hook（結束碼顯示 2），否則維持擋下。
- 新檔 `crates/oh-my-moda-hooks/src/hook/missing_script.rs`：純函式 `is_missing_script(event, from_plugin, stdout, stderr) -> bool`。全部成立才 true：事件為 `Stop`/`SubagentStop`（不論來源）或 `UserPromptSubmit` 且 `from_plugin`；stdout 去除空白後為空；stderr 含 `No such file` 或 `can't open`（區分大小寫）。`PreToolUse` 一律 false（安全條件）。
- `interrupt.rs`、`hook/decision.rs`：僅補 `Exit2` 欄位，行為不變；`hook/decision/tests.rs` 補 `stdout` 欄位。
- 新增 `hook/missing_script/tests.rs` 單元測試：三個事件、來源、stdout 空白、兩種字樣、大小寫不符、`PreToolUse` 各一例。

## 行為變更
- `Stop` / `SubagentStop` / `UserPromptSubmit(plugin)`：腳本檔不存在（stderr 含 `No such file`/`can't open`、stdout 空、exit 2）時只警告、不擋下，繼續處理下一個 hook。
- `PreToolUse` 的 exit 2 仍一律擋下，即使 stderr 含 `No such file`（安全條件，有測試覆蓋）。
- `Interrupt` 行為不變。

## 測試（GitHub run 編號）
- `oh-my-moda-hooks --lib hook`：run 52476422320，88 passed
- `oh-my-moda-cli sa348_missing_script`（t1–t7）：run 52476654695，60 passed
- `oh-my-moda-cli d209_`：run 52476911548，7 passed
- `oh-my-moda-cli d201_`：run 52477136517，9 passed
- 修正前失敗證據：run 52475305931（t1、t2、t7 失敗，t3–t6 通過）

## 文件
- `docs/usage.md`：補充 `Stop` hook 腳本檔不存在時只警告不擋下、`PreToolUse` 仍一律擋下（v0.12.0 起）。
- `docs/notes/swe/SA-348.md`：追加開發筆記。

Commits：`d9661bd29`、`5d4469d84`、`590dff22d`、`1b0dcc667`、`08e26e75a`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #969 9805bedb135f447379545d3c7e4cffc4be8663d2（pr_merge.py）
