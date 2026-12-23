**Task ID:** D-184
**PR:** #709 https://github.com/wusung/oh-my-moda/pull/709
**分支：** D-184-swe-20262316
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-184-swe-20262316
**Head：** ed1cbd04e91493921771a59d85e1eaf0a752abec
**標題：** D-184: 核准提示顯示 write、edit 的內容與差異
**開立：** task_pr.py 2026-12-23 15:16:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-184（REQ-307）兩張 PR 中的第 2 張；第 1 張是 #697（MCP、webfetch 與其他工具）。

核准 `write`、`edit` 之前，使用者現在看得到實際會寫入的內容，不再只有路徑。

- **write**：新檔顯示 `Create file` 與全部內容；既有檔顯示 `Overwrite file` 與差異。
- **edit**：顯示磁碟原內容與實際寫入內容的差異，前後各 3 行。混用 CRLF／LF 的檔案，會列出因換行統一而改變的其他行。
- **算不出差異時**：顯示全文並說明原因類別。開檔前先看檔案類型，不會卡在 FIFO。
- **路徑**：顯示實際開啟的絕對路徑；經過符號連結時另列 `links to:`。
- **防冒充**：行號固定在 4 格縮排、靠左對齊，檔案內容、路徑與參數的續行到不了這一欄。

`edit` 的新內容由 `tool/edit.rs` 的 `plan()` 算出，執行與提示共用，執行結果與錯誤訊息不變。`bash`、webfetch、MCP 與其他工具的提示不變。`fold_rows()` 為一般 ASCII 加了快速路徑，輸出不變。

**測試**：`cargo test --workspace --no-fail-fast` 3,222 通過、0 失敗；`cargo check --workspace --tests` 通過。新增 13 項 PTY 測試與差異、讀檔的單元測試。

**已知限制**：提示顯示後、核准前，檔案若被其他程式修改，`edit` 會套用在修改後的內容上（已寫入 `docs/usage.md`）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #709 04afbde7d2f64fa930c039e00db513d9724bcc2d（pr_merge.py）
