**Task ID:** D-216
**PR:** #746 https://github.com/wusung/oh-my-moda/pull/746
**分支：** D-216-swe-20262356
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-216-swe-20262356
**Head：** 474605203415c3eb971d3c1774352c45a31052cf
**標題：** D-216: 模式列與 API 錯誤格式對齊 Claude Code
**開立：** task_pr.py 2026-12-24 05:10:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式的模式列與模型 API 錯誤改為與 Claude Code 相同的格式（REQ-315 FR-315-10、FR-315-11）。

## 改動
- **模式列**：`  ⏵⏵ <模式> on (shift+tab to cycle)`，plan 與 manual 用 `⏸`。只有按 Esc 可以中斷時才加 `· esc to interrupt`；有執行中的 agent 時才顯示數量。每次重繪都依目前狀態產生。
- **API 錯誤**：`API Error: <狀態碼> <訊息>`，紅色斜體，不再印出整段 JSON。串流途中的錯誤沒有狀態碼（與 Claude Code 2.1.357 實測相同）。
- **安全**：端點的訊息會移除控制字元、併成一段並遮蔽憑證；除錯紀錄也一樣。
- **不變**：`-p`、`--output-format`、非終端輸出、結束碼、重試與備援判斷。
- 四支驗收腳本（SA-100、SA-203、SA-210、SA-255）同時接受新舊格式。

與 D-214 的衝突在 `bottom_bar.rs`：保留即時顯示，開始詢問時一律重畫。

## 測試
- 新增 `d216_mode_row_api_error` 13 項：修正前的程式有 12 項失敗，修正後全部通過；沒有 bwrap 的環境也通過。
- 新舊執行檔的非終端輸出比對 54 組，沒有差異（json 類只有時間與 uuid 不同）。
- 併入 main 後的完整測試：3865 passed、2 failed、9 ignored。兩個失敗都不是本 PR 造成：
  - `d198_queue::enter_updates_the_screen_quickly`：高負載時的計時失敗，重跑 6 次都通過。
  - `d215_tool_style::marker_is_updated_after_the_queue_grows_the_bar`：既有的不穩定測試，在不含本 PR 的執行檔上 8 次失敗 4 次。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #746 fb94b0ab617ab24645a7020e36e7372ad847184e（pr_merge.py）
