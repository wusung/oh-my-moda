**Task ID:** D-079
**PR:** #621 https://github.com/wusung/oh-my-moda/pull/621
**分支：** D-079-swe-20262228
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-079-swe-20262228
**Head：** 62ab6f8e24e0c9f842f70379b15cd0955338f9b5
**標題：** D-079: 新增或移除 MCP server 時保留其他條目原樣
**開立：** task_pr.py 2026-12-23 00:56:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-079　**分支：** D-079-swe-20262228　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-079-swe-20262228

## 問題
`~/.claude.json` 與 Claude Code 共用。`ommd mcp add`／`remove` 會用 ommd 的結構重寫檔內所有 MCP 條目：`timeout` 等欄位消失，並多出 `approved:false`、`headers:{}`、`url:null`。`.mcp.json`、`~/.ommd.json`、舊檔 `~/.claude/mcp.json` 有同樣問題。

## 修正
- 寫入介面改為「新增指定條目」與「移除指定條目」（`config/entry_edit.rs`），在原始 JSON 上只動那一條；移除所有整段覆寫 `mcpServers` 的函式。
- 三個檔都以同目錄暫存檔＋rename 寫回；symlink 寫到目標檔。`~/.claude.json`、`.mcp.json` 沿用原權限，`~/.ommd.json` 固定 0600。
- 檔案不是合法 JSON、根節點或 `mcpServers` 不是物件時，回報錯誤、非零結束、檔案不變。
- `add-json`、`add-from-claude-desktop` 不再把舊檔條目帶進 `~/.claude.json`。
- user、local 伺服器不需核准，`mcp list`／`get` 不再顯示 `Pending approval`，並照常做健康檢查；project 判定不變。
- `mcp list`／`get` 標示來自 `~/.claude/mcp.json` 的條目。

`project_file.rs` 改名為 `entry_format.rs`；`local_store/tests.rs` 測的是已移除的函式，由新測試取代。

## 本次更新：併入 main 解衝突
- 原因：main 合入 D-137，其 `session_load/user_choices.rs` 使用 `local_store` 的 `object_entry`、`write_atomic`，本分支已移除這兩個函式。
- 解法：`entry_edit.rs` 新增 `edit_state_project`，核准選擇改用它寫入 `~/.ommd.json`，此檔只有一套寫入實作。D-137 的核准判定與紀錄格式不變。
- 行為差異：`~/.ommd.json` 是 symlink 時，記錄核准選擇會寫到目標檔並保留 symlink（D-137 原本會換成一般檔）。新增單元測試 `record_keeps_symlink_and_private_mode`。

## 驗證（合併後的程式碼）
- `cargo check --workspace --tests` 通過；module lint OK。
- `cargo test --workspace --no-fail-fast`：2177 通過、0 失敗、2 ignored；含 `d079_mcp_preserve_entries`、`d137_mcp_project_approval`。
- 驗收腳本 `oh-my-moda/tests/acceptance/D-079.sh`（以本分支 debug 執行檔）全部 PASS，含先前失敗的 1c、4c。

## Commit（main..HEAD）
- 62ab6f8e2 D-079: 併入 main，解 D-137 衝突；核准選擇改用 entry_edit 寫入 ~/.ommd.json
- 4f475d367 D-079: Redo 新增或移除 MCP server 時保留其他條目原樣

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #621 5006f1433a443d632410d7b3aec886ce930a73cc（pr_merge.py）
