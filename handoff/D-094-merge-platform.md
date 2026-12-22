**Task ID:** D-094
**PR:** #635 https://github.com/wusung/oh-my-moda/pull/635
**分支：** D-094-swe-20262241
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-094-swe-20262241
**Head：** 77757039279ad6b0f4d5ea4e68eb6486581486f4
**標題：** Redo deniedMcpServers 錯誤訊息含路徑、serverUrl 共用一套比對、政策變數來源
**開立：** task_pr.py 2026-12-23 00:30:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-094（Redo）
**分支：** D-094-swe-20262241
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-094-swe-20262241
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-094-swe-20262241.md
**Commits（main..HEAD）：**
```
777570392 D-094: Redo deniedMcpServers 錯誤訊息含設定檔路徑、serverUrl 共用一套比對、政策變數讀 managed／使用者層 env
```

## 逐條對應退回原因
規格：REQ-115（4f9f8fcfc）；退回檔：docs/acceptance/D-094.md。

| 退回原因 | 修正 |
|---|---|
| AC-115-06a～e：錯誤訊息沒有設定檔路徑 | `load()` 把每層的完整路徑帶進錯誤訊息，格式為 `managed settings: deniedMcpServers[0] in <路徑>: …`；專案層相對路徑轉成絕對路徑 |
| 可用鍵漏列 `serverCommand` | 列舉鍵的訊息都含三個鍵 |
| FR-115-09／10：`:443`、結尾點、帳號密碼、沒有路徑可避開；`*.host:8443` 多擋 | 新增 `denied_mcp/url_match.rs`：不分有沒有 `*`，兩邊先正規化再逐段比對。含 REQ 補充的查詢字串、`#` 片段、`..` 化簡、`https://host/` 只比對根路徑，以及 OQ-6 |
| FR-115-12：政策變數沒有讀 managed `env` 與使用者層補值 | 新增 `denied_mcp/policy_env.rs`：優先序為 managed `env`、啟動環境、`:-default`、使用者層 `env`；專案層不參與。server 設定值仍只看行程環境 |

## 驗收條件：AC-115-06～11
- 單元測試：`denied_mcp/url_match/tests.rs`（AC-115-10）、`denied_mcp/policy_env/tests.rs` 與 `denied_mcp/tests.rs`（AC-115-06、11）。
- 端對端：`cli/tests/d094_denied_mcp_redo.rs`（AC-115-06 四個設定檔、AC-115-11 全表 8 列，以 `mcp list` 判定）。

## 本機測試
- `cargo check --workspace --tests`：rc=0。
- `cargo test --workspace --no-fail-fast`（分 lib/bins、integration、doc 三組）：2121 passed、1 failed、1 ignored。
- 失敗項是 `sa118_interrupt` 的 `second_sigint_ends_process_and_kills_interrupt_hook`，本 PR 沒有改到相關程式。單獨重跑該檔 3 次，每次 7 passed、0 failed；整組沒有再重跑。當時本機負載約 40。handoff/RELEASE-v0.8.0-main-prs-rel-swe-20262225.md 記錄過同一個失敗。
- QA 腳本以本分支執行檔實測：`D-094.sh` 全部 PASS（rc=0），四個 FR-115-10／12 的 INFO 案例都已隱藏；`SA-124.sh` 6 項 PASS。

## 給審查者
- 使用者層有兩個檔時，`env` 以 `~/.ommd/settings.json` 優先於 `~/.claude/settings.json`。
- `--settings` 指定檔的 `env` 不參與政策變數，因為 REQ 只列使用者層與 managed 層。
- 未涵蓋（讀碼判斷，未實測，REQ 沒有規定）：host 用百分號編碼、以 `\` 代替 `/` 等 URL 解析器會接受的寫法。
- 沒有修改 QA 腳本；INFO 案例是否改為正式檢查由 QA 決定。
- 退回檔沒有註明屬於其他任務的條件，因此沒有略過的項目。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #635 c8038656a67163219fcc7bb013d85040c391e755（pr_merge.py）
