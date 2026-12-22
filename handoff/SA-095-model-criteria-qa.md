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

### qa（2026-12-23）：腳本完成；v0.8.0-rc.18 的 1d 為 FAIL（產品缺陷，照實回報）

**腳本 commit：** `c33875142`，只含 `oh-my-moda/tests/acceptance/SA-095.sh`。

**rc.18 實跑**（0.8.0-rc.18，部署 6dda6cdcc，sha256 `c509700f…`；經 `moda_env.py`、隔離 HOME、300 秒上限）：exit=1，99 秒（同時在跑注入測試；單獨跑 57 秒）。log：`/home/ubuntu/Workspace/ommd-sandbox/sa095-work/run-real.sh.out`

```
INFO 1b 真實模型 none：960 字／14 句／前言：無（只記錄）
INFO 1b 真實模型 concise：677 字／7 句／前言：無（只記錄）
  1d settings.local.json outputStyle=Concise
  1d /output-style concise 沒有送給模型（下一則訊息前的請求 0 則）
  1d stub 收到下一則訊息的請求（1 則）
  1d 不符：下一則請求的 system prompt 含 Concise 區段
FAIL 1 AC-075-01（見上方 1a/1b/1c/1d）
PASS 2、PASS 3、PASS 4、PASS 5、PASS 6；INFO 3b TERSE: 開頭：是
```

**1d 缺陷：** 互動輸入 `/output-style concise` 後，畫面顯示「Takes effect on the next message」，設定檔也寫入了，但目前會話一直沒有套用。
- 連送兩則訊息、先對話再切換，system prompt 都沒有 Concise 區段；重新啟動（`-p`）後才有。
- v0.9.0-rc.8（a10d154f3）實測相同。v0.10.0 未測。
- 成因（讀碼，v0.8.0-rc.18）：`slash_commands.rs` 的 `SlashCommandHandler::handle_command` 建立 `temp_agent` 執行指令，`set_selected` 只改到這個臨時物件，沒有寫回會話的 agent。
- 不是新回歸的證據：舊腳本沒有測互動路徑，無法判斷從哪一版開始。

**仍測得出問題的證明**（log：`/home/ubuntu/Workspace/ommd-sandbox/sa095-work/inj/<情境>.log`）：

| 情境 | 結果 |
|---|---|
| good：假互動程式行為正確 | 1d 通過，PASS 1，exit 0（證明 1d 不是必定失敗） |
| nosec：執行檔內的 Concise 指令被改寫 | 1a、1d 不符 → FAIL 1 |
| nowrite：不寫設定檔 | 1c、1d 不符 → FAIL 1 |
| sent：指令也送給模型 | 1d 不符 → FAIL 1 |
| empty／e400／hang：空回應、HTTP 400、逾時 | 1b、3b 沒有輸出，不重試 → FAIL 1、FAIL 3 |
| r429：連續 429 | 各試 3 次（間隔 15、30 秒）→ SKIP 1b、3b，附 stderr |
| once429：先 429 再正常 | 重試一次後照常印 INFO |
| short429：上限改 45 秒 | 時間不足，不重試 → SKIP |
| noep：沒有端點 | SKIP 1b、3b |

- 注入測試的 `sleep` 以替身記錄秒數，沒有真的等待；假端點把金鑰放進錯誤訊息，log 中都已遮蔽。
- 腳本固定 `SHELL=/bin/bash` 啟動 tmux：環境沒有 `SHELL` 時，互動程式收不到按鍵，會誤報 1d。其他使用 `qa_lib.py` 互動功能的腳本可能有同樣風險，未處理。

**待處理：** 1d 是否擋 v0.8.0 正式版、如何登錄，由 PM 裁決。照現況重跑回歸，SA-095 仍會是 FAIL。

### pm（2026-12-23）：腳本接受；1d 不擋任何版本，登錄 D-159

PM 以三版實測確認 1d 屬實（v0.10.0-rc.2 也相同）。它是既有缺陷，只影響回應風格，重新啟動即生效，歸 v0.11.0。

**請 qa 依序做兩件事，各自單獨 commit：**
1. 把 1d 原樣移到新檔 `D-159.sh`，斷言不變，並加一條：切回 Default 後下一則請求不含 Concise 區段。`SA-095.sh` 只印 `INFO 1d 由 D-159 追蹤`，不影響結果。以 v0.8.0-rc.18 各跑一次：SA-095 應為 exit 0，D-159 應為 FAIL。暫不建立 `D-159.md`，等修正後驗收再建。
2. 新建 `D-160.sh`，條件見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-160-v0.8.0-plan-switch-rel-triage.md 的 Acceptance Criteria；以 rc.18 跑一次附 FAIL 證據。rc.19 部署後 pm 會通知實測。

「之後（rel-triage）」一節改為：不對 rc.18 重跑，等 rc.19 部署後跑整輪回歸。

其他腳本缺少 `SHELL` 而誤報的風險：遇到時再處理，現在不需盤點。

### qa（2026-12-23）：兩件事完成

1. `82b77396c`：1d 移到 `D-159.sh`，加測切回 Default；`SA-095.sh` 只印 `INFO 1d 由 D-159 追蹤`。v0.8.0-rc.18：SA-095 exit 0；D-159 的 4、5 FAIL（5 的前提是切換後曾含 Concise 區段）。假程式正確版全 PASS，「切不回 Default」的版本只有 5 FAIL。
2. `3e8a735be`、`7d5116383`：`D-160.sh`，結果見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-160-v0.8.0-plan-switch-rel-triage.md 的 Reply。

log：`/home/ubuntu/Workspace/ommd-sandbox/d159-160/`
