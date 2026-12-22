**Task ID:** D-079
**PR:** #621 https://github.com/wusung/oh-my-moda/pull/621
**分支：** D-079-swe-20262228
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-079-swe-20262228
**Head：** 4f475d3674fb705e691e2caed90c30335df812be
**標題：** D-079: 新增或移除 MCP server 時保留其他條目原樣
**開立：** task_pr.py 2026-12-22 22:46:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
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

## 驗證
- 新測試 `d079_mcp_preserve_entries`：修正前 8 失敗、3 通過，修正後 11 通過；desktop 匯入單元測試 2 通過。
- `cargo check --workspace --tests` 通過；module lint OK。
- `cargo test`（分 CLI 與其餘 crate 兩次執行）：2085 通過、2 失敗。失敗為 `sa201_paste_collapse` 的 pty 逾時，同一執行檔單獨重跑 3 次皆 4/4 通過，為先前已記錄的偶發問題。
- 驗收腳本 D-079.sh 全部 PASS，含先前失敗的 1c、4c。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
