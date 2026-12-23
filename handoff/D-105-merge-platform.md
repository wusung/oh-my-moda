**Task ID:** D-105
**PR:** #655 https://github.com/wusung/oh-my-moda/pull/655
**分支：** D-105-swe-20262260
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262260
**Head：** b11582d4e5b47a9a529685da5f0a3c70746c8c8d
**標題：** D-105: 分類器回空白時重問一次，仍空白就不放行
**開立：** task_pr.py 2026-12-23 04:14:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
auto mode 的權限分類器有時正常結束卻沒有回覆文字（例如只輸出 thinking），原本這時動作一律不放行。這個 PR 讓分類器在這種情況下重問一次；第二次明確回覆 `allow` 才放行，仍然空白就不放行。

真實模型的重問成效尚未量測，由 qa 在部署後進行。**本 PR 不宣稱試跑問題已解決。**

## 行為變更

- **多等最多 30 秒：** 每個動作最多 2 次分類器請求，各自 30 秒逾時，合計最多 60 秒。只有空白回應才重問；明確拒絕、無法解析、輸出達上限、HTTP 錯誤與逾時都不重問。
- **新的失敗訊息「沒有判定結果（已重問 1 次）」：** 兩次都空白時顯示，原本顯示「回應無法解析」。
- **新的失敗訊息「輸出達上限」：** 回應被 `max_tokens` 截斷時顯示，原本顯示「其他失敗」。
- **分類器請求不再帶 `thinking`：** `MAX_THINKING_TOKENS` 只影響主對話。
- **debug log：** 每次請求與結果都有 `attempt=`；空白時另記 `error=empty_response`、`stop_reason`、`thinking_chars`、`output_tokens`，不記 thinking 內容。

失敗後的處理不變：互動模式詢問使用者，`-p` 拒絕該動作並以結束碼 1 結束。

## 驗收條件

REQ-180 的 AC-180-11～16、AC-180-18～21；AC-180-17（D-128）仍須通過。

## 審查重點

- 重問在 `classifier/attempt.rs`，失敗類別與指引移到 `classifier/failure.rs`。
- D-125 的測試仍斷言不放行，只更新預期的失敗類別。

## 測試

- `cargo check --workspace --tests` 通過；workspace 測試 0 failed（2312 passed）；`module_lint` 通過。
- 新增的 9 項端到端測試在修正前全部失敗，修正後全部通過；互動模式與 `-p` 分開測，並計算分類器請求數。
- AC-180-19（第二次請求逾時）只有單元測試：以縮短的逾時值驗證重新計時，另確認預設值為 30 秒。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #655 a9d94c61eb6f6ce89afd2515114131dbddb9697c（pr_merge.py）
