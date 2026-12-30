**Task ID:** SA-365
**PR:** #1033 https://github.com/wusung/oh-my-moda/pull/1033
**分支：** SA-365-swe-20262685
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262685
**Head：** ccf2f407caa05f80e803e6e112fb23217f5b685c
**標題：** 新增 Chat Completions 模型用戶端（串流、重試與錯誤處理）
**開立：** task_pr.py 2026-12-30 14:54:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-365
分支: SA-365-swe-20262685
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262685
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262685.md 、 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262694.md

## 範圍

REQ-323 第 1b 批的第一段：在 `oh-my-moda-model` 新增 Chat Completions 用戶端模組。**還沒有接到 CLI**，使用者不能選用，現有行為不變。接到設定與選用流程、以及第 2 批（Responses）由後續 PR 完成，所以合入後 SA-365 維持 In Progress。

## 改動（`oh-my-moda-model/src/chat_completions/`）

- `config.rs`、`headers.rs`：供應商設定與自訂標頭；`Debug` 不印標頭值。`User-Agent` 固定為 `ommd/<版本>`。
- `request.rs`：把 ommd 的對話與工具轉成 Chat Completions 請求。
- `events.rs`：把串流片段轉成 ommd 既有的事件格式，含工具呼叫累積、推理文字、用量與錯誤分類。
- `client.rs`：送出請求、讀取 SSE 或 JSON 回覆、重試。收到 `[DONE]` 就結束讀取；停止原因之後才斷線時視為完整回覆；不跟隨重新導向。
- `models.rs`：`GET {baseURL}/models`，不自動補 `/v1`。
- `src/error.rs`：新增 `provider_http_error`。供應商錯誤訊息含供應商 id、主機與狀態碼；只有 401 列出金鑰來源，不含金鑰與標頭值。
- `anthropic.rs` 與 `anthropic/` 的三個檔只放寬可見性，供共用，行為不變。

## 測試（GitHub Actions）

| 測試 | commit | 結果 |
|---|---|---|
| `oh-my-moda-model` 整合測試（全部） | `ccf2f407c` | 120 過，0 失敗（run 52697915718） |
| `oh-my-moda-model --lib`（全部） | `ccf2f407c` | 140 過，0 失敗（run 52698120769） |
| `oh-my-moda-model` 整合測試（全部） | `790646e61` | 119 過，1 失敗（run 52696296450）：`custom_headers_not_sent_by_chat_completions` 的對照段沒有設定模型名稱，已在 `ccf2f407c` 修正 |
| 整合測試，過濾 `sa365_chat_completions` | `286957a4c` | 5 過，17 失敗（run 52693414601）：假伺服器丟掉與標頭同時到達的本文，已在 `790646e61` 修正 |

整合測試以本機假伺服器執行，沒有連到真實供應商。`2bbb9acda` 的整合測試檔曾編譯失敗（run 52685815865），已修正。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1033 d4f1a58fadc286d2f3aa9676e86ced6b743266fb（pr_merge.py）
