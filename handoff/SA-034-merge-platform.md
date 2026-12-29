**Task ID:** SA-034
**PR:** #1010 https://github.com/wusung/oh-my-moda/pull/1010
**分支：** SA-034-swe-20262661
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-20262661
**Head：** e202fe3a6a5344a84aa9eb19a01cc8ca4a2ada19
**標題：** -p 支援 --max-budget-usd，花費改為實際估算
**開立：** task_pr.py 2026-12-30 05:14:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-034 第 1 批，REQ-034）

`ommd -p "<提示>" --max-budget-usd 2`：本次執行的預估花費達到上限時停止，訊息、結果欄位與結束碼和 Claude Code 相同。

- 每次模型回應後檢查。達到上限的回應仍計入花費；該回應要求的工具不執行，也不再送出請求。
- 主代理、前景子代理、fallback 模型、自動壓縮與 auto 權限分類器共用同一個總額。
- 會話紀錄保留最後一則回應，並替沒有執行的工具補上結果，之後可以用 `--continue` 接回。
- 無效的金額在送出請求之前以結束碼 1 拒絕。互動模式接受旗標，但不生效。

## 行為變更（需列入 v0.12.0 changelog）

- `-p` 結果的 `total_cost_usd`：沒有單價的模型改用預設價估算（以前是 0）、計入快取 token 與子代理，不再乘 1.1。
- 結果新增 `modelUsage.<模型>` 的 `costUSD`、`costBasis`；`usage` 的兩個快取欄位改為實際值（以前固定為 0）。

說明在 `docs/usage.md`「花費上限 `--max-budget-usd`」。

## 不在本次

- 接回會話時 `total_cost_usd` 包含先前花費（AC-034-14）：第 2 批。
- stream-json 多輪輸入（AC-034-07）：等 SA-031。
- 停止背景子代理（AC-034-13）：ommd 目前沒有背景子代理。
- 端點單價：moda 的模型清單目前沒有單價欄位。
- `-p "/code-review"` 的花費不計入，也不受上限限制。

## 測試（GitHub Actions）

- config 單元測試：`run_cost`、`price_table`
- agent 單元測試：`run_budget`、`loop_::`、`classifier`
- cli 整合測試：`sa034_`、`sa012_`、`sa196_`、`sa039_`、`sa347_`、`sa133_`、`d111_`、`d243_`、`d217_`、`sa381_`

以上全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1010 aa031bbf7e65bcf74d34003f0db72cc8e011d059（pr_merge.py）
