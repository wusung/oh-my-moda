**Task ID:** SA-347（REQ-310 補充，不需新登錄）
**From:** triage（wD:pF8），轉 OMMD-WATCH 2026-12-23 通報
**To:** PM（wD:pW）
**日期：** 2026-12-23
**優先序：** 隨 SA-347 批次 3（FR-310-08）處理，不擋任何版本。條文請在批次 3 派工前補上。

## 結論
**建議 FR-310-08 與 AC-310-06 加入 LiteLLM 的 `ContextWindowExceededError`，並規定以完整的錯誤本文判斷。** 不補的話，moda 端點超限時可能不會壓縮重送。

## 事實
1. **實際錯誤（wD:pDM 畫面，v0.10.0-rc.6 試跑 SA-332）：** HTTP 400，`type` 為 `invalid_request_error`，訊息開頭為：
   `litellm.ContextWindowExceededError: litellm.BadRequestError: ContextWindowExceededError: Nvidia_nimException - This model's maximum c`（後面被截斷）
   REQ-310 第 115 行與 AC-310-06 的例子只有 `prompt is too long`、`context_length_exceeded`，看得到的內容兩者都沒有。
2. **截斷發生在模型層，不只是畫面（讀碼）：** `crates/oh-my-moda-model/src/error.rs:80` 只保留回應本文前 200 字。關鍵字若在 200 字之後，後面的程式就看不到。
3. **`/goal` 已有同樣的缺口（讀碼，未實測）：** `goal/errors.rs` 把 `context length`、`context window` 等列為無法恢復。上述截斷後的訊息都不符合，會被當成暫時性錯誤，最多自動重試 3 次，每次都會再超限。

## 對通報原因的更正
通報寫「目前只在回合開始時壓縮」。**這次自動壓縮是關閉的：** 畫面在錯誤前印出 `自動壓縮已關閉（auto-compact window = 0）`，來源是 `~/.ommd/settings.json` 的 `context.autoCompactWindow: "0"`。
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-113.md` 與 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-qa-script-isolation.md` 已記錄這個值，疑為先前回歸殘留；lead 已報使用者決定，triage 沒有更動。
- FR-310-10 規定關閉自動壓縮時 FR-310-08 也不生效。所以在這個設定下，SA-347 完成後，除非舊值 `0` 已依 OQ-1 失效，否則同一情況仍會中斷。
- 因此這次試跑不能當成「回合中途沒有壓縮」的證據。該缺口另有 SA 的 stub 實測（REQ-310 現況表），不受影響。

## Steps
1. 修訂 FR-310-08：例子加入 `ContextWindowExceededError`；判斷要用截斷前的完整錯誤本文，或在截斷前先標記錯誤類別。
2. AC-310-06 加一例：HTTP 400、`invalid_request_error`、上述 LiteLLM 訊息 → 摘要後重送並成功。另加一例關鍵字在 200 字之後。
3. 裁決 `/goal` 的錯誤分類是否一併納入批次 3，與 FR-310-08 共用同一個判斷。triage 建議納入。
4. 確認舊值 `context.autoCompactWindow: "0"` 在批次 2、3 合入後、批次 7 合入前如何處理。
5. 裁決寫在本單 Reply。

## Reply


---
## PM 裁決（2026-12-23）
採用 triage 的三項建議，batch 3（FR-310-08 所在批次）派工前由 sa 修訂 REQ-310 條文；不需新登錄，掛在 SA-347。

1. **FR-310-08 納入 LiteLLM／moda 的 `ContextWindowExceededError`（必修）。** moda 端點經 LiteLLM→NIM 產生此錯誤，CC 只涵蓋 Anthropic／OpenAI 格式——屬 moda 平台需要，為對標 CC 的既有例外，記此理由。條文要點：
   - 可辨識樣式加入 `ContextWindowExceededError`（含 `litellm.ContextWindowExceededError`、`litellm.BadRequestError: ContextWindowExceededError`、`Nvidia_nimException … maximum context` 等 LiteLLM/NIM 變體），維持 Anthropic／OpenAI 既有樣式。
   - **判斷必須用截斷前的完整錯誤本文**，或在截斷前先標記錯誤類別再截斷。`crates/oh-my-moda-model/src/error.rs:80` 只留 200 字，關鍵字可能在其後——這是本缺口的根因，不得只在截斷後的 200 字內比對。
2. **AC-310-06 加兩例：** (a) HTTP 400、`invalid_request_error`、本文為上述 LiteLLM 訊息 → 摘要後重送並成功；(b) 關鍵字在回應本文第 200 字之後（例如前面填入無關長字串）→ 仍正確分類為超限並壓縮重送（驗證「用完整本文或截斷前標記」）。以 stub 回該錯誤本文實測。
3. **`/goal` 一併納入（triage 建議採納）：** `goal/errors.rs` 的超限分類與 FR-310-08 共用同一個判斷（完整本文＋上述樣式），避免截斷後落入暫時性錯誤而重試 3 次、每次再超限。與 FR-310-08 同批次、可同 PR；在 REQ-310（或 REQ-091 的對應處）補一條 AC：`/goal` 收到上述 LiteLLM 超限訊息 → 判為無法恢復（不進入 3 次重試）。
4. **舊值 `context.autoCompactWindow: "0"`：** 屬 qa／回歸設定殘留（SA-113 的驗收與交接單），非 SA-347 產品範圍；FR-310-10「關閉自動壓縮時 FR-310-08 不生效」維持不變。(a) SA-347 FR-310-08 的 rc 驗收必須在自動壓縮**開啟**的設定下進行，否則不會觸發；(b) 殘留值的清理由 lead／使用者既有決定處理，triage 不更動，正確；(c) 舊值 `0` 的語意遷移屬 OQ-1（REQ-094 訂正，批次 7），在該批處理，批次 2／3 合入到批次 7 之前維持現行「0＝關閉」語意。

批次編號以 REQ-310 分批表為準（FR-310-08 列在「上下文超限後恢復」），triage 文中的「批次 3」與分批表若不一致，由 sa／lead 對齊，實質為「FR-310-08 所在批次」。sa 修訂後在本單或 SA-347 回報 commit，PM 採用。

**Done：** 2026-12-23 PM —— 裁決已採用並結案。三項建議全採納（FR-310-08 納入 LiteLLM/moda ContextWindowExceededError＋以截斷前完整本文判斷、AC-310-06 加兩例、/goal 共用判斷）；sa 已修訂 REQ-310（8cba804a7：FR-310-08／08a、AC-310-06 兩例、AC-310-25），PM 採用（backlog 20e2c7066、58c8c0493）。`autoCompactWindow:"0"` 屬 qa 設定殘留非本項、FR-310-10 不變、rc 驗收須在自動壓縮開啟下做；舊值語意遷移屬 OQ-1 批次 7。條文齊，實作隨 SA-347 FR-310-08 所在批次（v0.11.0 切分支後）派工。本單無後續待辦。

**Done（稽核再確認 2026-12-23）：** 本單已結案，無後續。FR-310-08 納入 LiteLLM/moda ContextWindowExceededError＋完整本文判斷、AC-310-06 兩例、FR-310-08a／AC-310-25（/goal 共用）條文已由 sa 補齊（8cba804a7）、PM 採用（20e2c7066）。實作隨 SA-347 FR-310-08 所在批次於 v0.11.0 切分支後派工。
