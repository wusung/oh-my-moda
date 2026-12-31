**Task ID:** D-240
**PR:** #1103 https://github.com/wusung/oh-my-moda/pull/1103
**分支：** D-240-swe-20262783
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-240-swe-20262783
**Head：** 0bc7e1fc89905bc60366a96504689aad87044e7e
**標題：** modelPricing 接受 Claude Code 的 multiplier 與 overrides
**開立：** task_pr.py 2026-12-31 21:22:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-240
**分支:** D-240-swe-20262783

## 內容

managed 設定的 `modelPricing` 接受 Claude Code 的格式（REQ-081 FR-081-08～10），用於 `/usage`、狀態列、`-p` 的 `total_cost_usd` 與 `--max-budget-usd`。原本 `multiplier`、`overrides` 會被當成模型名稱，設定沒有作用也沒有警告。

- `multiplier` 乘在所有算得出的費用上。
- `overrides` 的單價照寫的值計算，不加計 1.1 倍。鍵是內建模型的 ID 時，也適用帶日期與雲端供應商的 ID；其他鍵只適用完全相同的 ID。
- `claude-haiku-5-5` 可另寫 `longPrompt`，依單次請求判斷。
- 無效的列、`multiplier` 或 `longPrompt` 單獨捨棄，其餘照用。
- 每個問題在 stderr 警告一次，寫出鍵的路徑與原因。`-p` 也會顯示；狀態列不顯示。
- 既有格式照舊，另接受 `cacheWrite5m`、`cacheWrite1h`。缺少的單價仍以 0 計，現在會警告。

`run_cost/tests.rs` 的 `price_sources_in_order` 要求沒有警告，資料因此補上 `cacheRead`、`cacheWrite`；預期值不變。

## 測試

Commit `0bc7e1fc8`：

- oh-my-moda-config `--lib`：1312 項通過（run 52969914111）
- oh-my-moda-agent `--lib`：1656 項通過（run 52970210397）
- oh-my-moda-cli `d240_`：3 項通過（run 52970566706）
- oh-my-moda-cli `sa034_`：11 項通過（run 52970876316）
- oh-my-moda-cli `sa100_`：5 項通過（run 52971150881）
- oh-my-moda-cli `--lib`：318 項通過（run 52971713681）

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1103 f1fa89978125c6fcc2ec4b7cca5fa08eb64891a5（pr_merge.py）
