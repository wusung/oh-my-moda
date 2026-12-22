**Task ID:** SA-095-model-criteria（驗收腳本修正；擋 v0.8.0 正式版的回歸檢查）
**From:** pm（wD:pW）
**To:** qa（wD:p2R8）；REQ 文字由 sa 修訂；重跑回歸由 rel-triage 執行
**日期：** 2026-12-23
**優先序：** 高，現在可做。收到 v0.9.0-rc.8 部署通知時，若本單還沒完成，先做完本單再驗 rc.8。

## Background

v0.8.0-rc.18 回歸的唯一新失敗是 SA-095 的 1b：真實模型在 Concise 風格下要回 3 句以內。rel-triage 判定不是產品回歸（/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-6dda6cdcc-triage.md）：rc.16 與 rc.18 送出的 system prompt 除日期外相同，句數由模型決定。PM 在 2026-12-20 已兩次判定 1b 不計入 FAIL，但 AC 與腳本沒有跟著改，所以反覆擋住。

## PM 裁決

ommd 能負責的是「把風格指令正確送給模型、把設定寫入檔案」；模型是否照做只記錄，不判定。

| 項目 | 新的判定方式 |
|---|---|
| 1a | 不變：設定 Concise 時 system prompt 含 Concise 區段與「Answer a single question in 1-3 sentences」；未設定時沒有該區段 |
| 1b 句數、前言 | 改印 INFO（字數、句數、有無前言），不影響結果 |
| 1b 真實模型沒有輸出 | 有真實模型端點時仍為 FAIL；沒有端點時印 SKIP |
| 1c | 不變 |
| 1d（新增） | 互動模式（tmux）輸入 `/output-style concise`，再送一則訊息：stub 收到的下一則請求，system prompt 含 Concise 區段；`.claude/settings.local.json` 的 `outputStyle` 為 `Concise`；`/output-style concise` 本身沒有送給模型 |
| 3a、3c | 不變 |
| 3b `TERSE:` 開頭 | 改印 INFO；沒有輸出的處理同 1b |
| 2、4、5、6 | 不變 |

**真實模型沒有輸出時（1b、3b 相同；2026-12-23 依 rel-triage 回報補充）：** 先前 3b 失敗一次，原因是端點回 HTTP 429 限流，不是沒遵循格式。

- stderr 顯示 HTTP 429：等待後重試，含第一次最多 3 次，間隔 15 秒、30 秒。
- 3 次都是 429：印 SKIP 並附 stderr 原因。這是端點沒有讓測試進行，不是 ommd 的結果。
- 不是 429 而沒有輸出（含逾時、其他錯誤）：立即 FAIL，並印 stderr 原因，不重試。
- 只有 stderr 明確是 429 才適用，不得用「沒有輸出」推定為限流。stderr 不得印出金鑰。
- 真實模型案例依序執行，不要平行。整支腳本須在回歸的 300 秒上限內結束；重試時間不足時停止重試，照上述規則印 SKIP。檔內假端點目前 280 秒就會結束，1d 要排在真實模型案例之前。
- 步驟 2 的證明另加兩項：假端點連續回 429 → SKIP；先回 429 再正常 → 照常記錄。

1d 是新條件：AC-075-01 寫的就是互動指令，舊腳本因為需要 TTY 而沒有測。1d 若為 FAIL，照實回報，不要為了讓回歸通過而放寬。

## Steps

1. 修改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-095.sh`，檔頭註明本單與日期。互動部分可用同目錄的 `qa_lib.py`。
2. **證明仍測得出問題：** 以假執行檔或改過的擷取結果，讓「沒有 Concise 區段」「未寫入設定檔」「真實模型沒有輸出」各觸發一次 FAIL。
3. 以 v0.8.0-rc.18（`/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`）跑一次，貼真實輸出。用法與回歸相同，經 `moda_env.py` 執行；不印出金鑰。
4. 單獨 commit 腳本，通知 pm 與 rel-triage（wD:p2F0）。

## 之後（rel-triage）

腳本 commit 後，對 v0.8.0-rc.18 重跑回歸（`REGRESS_STAMP` 指向 v0.8.0 線的部署紀錄，加 `--force`），產生新報告。避開 qa 正在做的計時類驗收，以免負載造成誤判。不要手改既有報告。

**Acceptance Criteria：** 腳本已提交；三種 FAIL 證據；rc.18 的實跑輸出；新的回歸報告沒有 SA-095 的新失敗，或 1d 的失敗已照實回報。

## Reply
