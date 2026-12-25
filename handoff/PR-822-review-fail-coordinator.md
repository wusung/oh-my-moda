**Task ID:** PR-822-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #822（`pr/redo-clarify`，https://github.com/wusung/oh-my-moda/pull/822）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-822-review.md 的 Reply 區。
2. 要修：在原分支 `pr/redo-clarify` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 89d0921d37301711dd3a9f31998b18a39977d8da）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `89d0921d37301711dd3a9f31998b18a39977d8da`；handoff/PR-822-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-822-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-822-review.md）]
> 
> **Head：** 89d0921d37301711dd3a9f31998b18a39977d8da
> **Review：** FAIL
> - scripts/lib-roles.sh｜實作缺陷｜needs_clarify（:156）放寬「釐清完成」比對，clarify_note（:157）仍只認 `**釐清完成：**`。輸入「`**分類：需求待釐清**` 換行 `**釐清完成：不需重派**`」（或半形冒號 `**釐清完成:** 不需重派`）→ needs_clarify 為假、clarify_note 為空、no_redispatch 為假 → redo_next（:178-181）在無其他略過條件時回傳該 ID，已裁決「不需重派」的任務仍派給 swe。改動前此輸入維持待釐清、不派 dev。修正：兩者共用同一比對式，並補「不需重派」各格式的測試。
> - scripts/lib-roles.sh｜實作缺陷｜分類行接受清單前綴 `- `，釐清完成行不接受（:156）。輸入「`- **分類：需求待釐清**` 換行 `- **釐清完成：** 2026-12-25 PM —— 不需重派：理由`」→ needs_clarify 恆為真，pump.sh:259-260 持續推 PM 釐清（間隔參數 1800），不會解除。修正：釐清完成行同樣接受 `(- )?`（needs_clarify 與 clarify_note 一併改）。
> 
> 兩個檔案的 diff 已讀完。SA-119 的分類行格式（docs/acceptance/SA-119.md:50）可被新比對式認得，commit 宣稱的目的已達成；失敗原因是釐清完成行的處理前後不一致。以上結論來自閱讀程式與比對式，本 review 無法執行指令，未實跑測試。
> 
> **備註：**
> - scripts/py/work_audit.py:904-906 仍用舊比對式。SA-119 格式在 pump.sh 歸 PM，在 work_audit 仍歸 lead（Redo），與其 docstring「同 needs_clarify」不符。此歸屬在改動前即如此，建議同批修正。
> - 新增的字元類 `[：:]` 在 C／POSIX locale 下只比對單一位元組，標準格式 `**分類：** 需求待釐清` 會漏判；舊的字面比對無此問題。lib-roles.sh 未固定 locale，未確認是否有呼叫端在 C locale 執行。建議改用 `(：|:)`。

## Reply

### Reply（coordinator 2026-12-26 00:36）
**Done（coordinator 2026-12-26 00:36）：** PR #822 已關閉，由 PR #823（分類「需求待釐清」不派 swe，已合併）取代。review 的兩項實作缺陷（needs_clarify 與 clarify_note 比對式不一致；釐清完成行不接受 `- ` 前綴）已在 #823 以共用比對式修正。未修：review 備註的 scripts/py/work_audit.py:906 仍用舊的 `**分類：**` 比對式，SA-119 的 `**分類：需求待釐清**` 格式在 work_audit 仍歸 lead，列為後續待辦（另開 pr/*）。
