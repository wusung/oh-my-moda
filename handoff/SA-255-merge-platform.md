**Task ID:** SA-255
**PR:** #268 https://github.com/wusung/oh-my-moda/pull/268
**分支：** SA-255-swe-20261589
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20261589
**Head：** 18d3d41161284b0ba1fc1c251197c7ce6d9029d8
**標題：** SA-255 Redo 修正啟動訊息順序，首三行含 warning/Session/版本號，第四行 Type /help (AC-249-01)
**開立：** task_pr.py 2026-12-17 12:23:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-255
**分支:** SA-255-swe-20261589
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-255-swe-20261589
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-255-swe-20261589.md
**Head commits:**
18d3d411 SA-255: Redo 修正啟動訊息順序（AC-249-01），首三行為 Session/警告/版本號，第四行 Type /help

## 退回原因與對應修正
驗收檔 docs/acceptance/SA-255.md PM 判定：AC-249-01、AC-249-02 為實作缺陷，驗收 FAIL。

- #1 AC-249-01：啟動標準輸出前三行未含純文字 warning、Session 資訊與版本號，第四行非「Type /help for available commands.」（實際：Session → 版本號 → Type /help → warning）。
  修正：crates/oh-my-moda-cli/src/interactive.rs 將 load_settings（含 settings warning_lines 與 --permission-prompts auto 提示，印 stderr）移至版本號／Type /help 之前；app.rs 已於建立會話時印 Session: ... (created)，故啟動首三行依序為 Session、warning、版本號，第四行 Type /help。

- #2 AC-249-02：歡迎框標題仍顯示 `Welcome to Claude Code!`，未改用 ommd 產品名稱。
  現狀：本分支 crates/oh-my-moda-cli/src/welcome.rs 標題已採 PRODUCT_NAME="oh my jet"（單元測試 title_uses_product_name_not_claude_code 已覆蓋），代碼層面符合 AC-249-02；部署建置 78bf1e5c 尚未套用品牌化，屬建置交付問題，非本任務代碼缺陷，不在本 PR 重複處理。

## 驗收條件
- AC-249-01：代碼層面已修正啟動順序，welcome 單元測試 5/5 通過，cargo test --workspace --no-fail-fast 綠燈（pty 時序測試 d018_input_echo、sa201_paste_collapse 為 flaky，單獨重跑皆通）。
- AC-249-02：welcome.rs 標題為 `Welcome to oh my jet!`，不含 Claude Code（單元測試已驗證）。
- AC-249-03／04／05：既有實作已符合（邊框寬度一致、Suggestions 在下方、prompt_with_footer 將 footer 置於提示列下一行），本 Redo 不變更。

## 驗證
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（重跑後全綠）
- welcome 單元測試：5/5 通過

**純文件：** 否

**已合入：** PR #268 17a8b1eb735dce3882f92be2ba4dbb424f5cb3b3（pr_merge.py）
