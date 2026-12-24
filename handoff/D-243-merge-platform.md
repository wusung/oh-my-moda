**Task ID:** D-243
**PR:** #784 https://github.com/wusung/oh-my-moda/pull/784
**分支：** D-243-swe-20262387
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-20262387
**Head：** eaf5cf88c12c7f4168ba26b19ff0586b826caa9c
**標題：** D-243: 狀態列的上下文用量改以最近一次回應計算
**開立：** task_pr.py 2026-12-24 19:50:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正狀態列的 `context_window`：以主對話最近一次模型回應計算，不再逐輪累加（REQ-076 FR-076-08，目標 v0.12.0）。

**改動**
- `Usage` 加入兩個快取 token 欄位；串流、非串流、transcript 與 `assistant` 事件都帶上。舊 transcript 沒有這些欄位時視為 0。
- 百分比的分母為自動壓縮視窗，關閉時為 `context_window_size`。
- 第一次回應前，以及自動壓縮後到下一次回應前，百分比與 `current_usage` 為 `null`；內建狀態列顯示 `ctx --`。
- 端點沒有回報用量，或回覆被中斷時才估算。
- `cost.*`、`/usage`、goal 花費與 `-p` 結果的數值不變。

**行為變更：** 自訂狀態列腳本須處理 `null` 百分比。

**測試**
- 新增 `d243_statusline_context.rs` 13 項：修正前 12 項失敗，`cost` 對照項通過；修正後全部通過。
- 併入 main 前全部 294 個測試執行檔通過；併入後重跑 `cargo check` 與狀態列相關測試。doctest 未在本機執行。
- 三個既有測試因 FR-076-08 調整，清單在交接單 Reply。

**限制：** `/compact` 指令尚不存在（SA-347），壓縮後的行為只以自動壓縮驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #784 09a3cc0c002dcbbb48c43711a5a883eab3bc3194（pr_merge.py）
