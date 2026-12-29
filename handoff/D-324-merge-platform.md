**Task ID:** D-324
**PR:** #1009 https://github.com/wusung/oh-my-moda/pull/1009
**分支：** D-324-swe-20262659
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-324-swe-20262659
**Head：** a29807ed2b83b63bb1260409a42cb9b436b9dabf
**標題：** 用量逐次請求計算，端點沒有回報時才以文字估算
**開立：** task_pr.py 2026-12-30 04:37:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-324、D-279，REQ-081 FR-081-11）

`/usage`、`/cost`、`/stats`、同名子命令、breakdown 與狀態列的花費，改用同一份逐次請求的計算：

- **D-324：** 端點沒有回報用量時，會話紀錄仍有一筆只含耗時的 `usage`，以前被當成已回報，因此顯示 0。現在以對話文字估算，並標示「部分為本地估算」。舊會話也適用。
- **D-279 剩餘部分：** breakdown 的總量不再重複加上使用者輸入與工具結果的估算，並計入快取讀寫；各資源的 share 最多 100%。

`/usage` 與狀態列的重複計算先前已修正，這次補上端到端測試（AC-081-13～17）。

## 行為變更（需列入 v0.12.0 changelog）

- 端點沒有回報用量時，`/usage` 與狀態列的花費不再是 0。
- Breakdown 的 share 會與舊版不同；含估算時，標題列標示「部分為本地估算」。

說明在 `docs/usage.md`「CLI 設定（`ommd usage`／`ommd cost`／`ommd stats`）」。

## 測試（GitHub Actions）

- 單元測試：config `price_table`、agent `request_cost`、cli `statusline`
- cli 整合測試：`d243_`（含新增的 `d279_`、`d324_`），連跑兩次

以上全部通過。更新說明時 `sa100_`、`sa096_`、`sa377_`、`d124_`、`sa012_` 還沒跑完，以本 PR 的 CI 結果為準。`commands/usage` 的單元測試屬於 `ommd` 執行檔，由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1009 100fb64572f79a210267f0274d692446b3547dae（pr_merge.py）
