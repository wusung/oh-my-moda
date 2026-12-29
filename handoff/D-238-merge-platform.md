**Task ID:** D-238
**PR:** #1001 https://github.com/wusung/oh-my-moda/pull/1001
**分支：** D-238-swe-20262652
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-238-swe-20262652
**Head：** 3795bcd1adcc6e74336a32fe22fcd067590091fc
**標題：** 內建價格表改用官方單價，快取寫入與長提示分級計價
**開立：** task_pr.py 2026-12-30 03:22:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-238 第 2 步，REQ-034「內建價格表核對」）

`/usage`、`/cost`、`/stats` 與狀態列的花費改用官方單價。

- 價格表依官方價格頁更正，並補上現行模型。舊表的 Opus 4.5 是官方價的 3 倍，快取寫入單價偏低。
- 快取讀寫計入花費；寫入依端點回報分 5 分鐘與 1 小時計價，沒有細分時以 5 分鐘計。
- Haiku 5.5 逐次請求依提示長度（含快取）分兩級，門檻 100,000 tokens。
- 表中沒有的名稱（例如 `moda-opus`）沒有單價，不再依系列名稱推測。

## 行為變更（需列入 v0.12.0 changelog）

- 同一會話顯示的花費會與舊版不同。
- `moda-opus` 等不在表中的模型改為「未計入」，狀態列與 `-p` 的花費為 0；要計價請設定 `modelPricing`。
- 會話紀錄的 `usage` 在端點有回報時多 `cache_creation` 物件，格式與 Anthropic API 相同；舊紀錄照常可讀。

## 不在本 PR（SA-034）

`-p` 的快取計價、Haiku 5.5 分級、未知模型的預設價，以及不乘 1.1。

## 測試

- config 單元測試：每個模型以五種用量各 1M tokens 核對、名稱變體、未知名稱、長提示分級、`modelPricing`
- 其他單元測試：model `anthropic`、agent `compact`、cli `statusline`；`/usage` 的 bin 單元測試由本 PR 的 CI 執行
- cli 整合測試：`d243_`（含 1 小時快取寫入與接回會話）、`sa100_`、`d124_`、`sa377_`、`sa012_`、`sa347_`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1001 a419f6e69b0892540585543d91627dc8e7303423（pr_merge.py）
