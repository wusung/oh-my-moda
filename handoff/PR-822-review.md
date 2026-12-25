**Task ID:** PR-822-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #822（分支 `pr/redo-clarify`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 89d0921d37301711dd3a9f31998b18a39977d8da
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-822/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-822/PR.diff | 17／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-822/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-822/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-822/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `89d0921d37301711dd3a9f31998b18a39977d8da`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-822-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 89d0921d37301711dd3a9f31998b18a39977d8da
**Review：** FAIL
- scripts/lib-roles.sh｜實作缺陷｜needs_clarify（:156）放寬「釐清完成」比對，clarify_note（:157）仍只認 `**釐清完成：**`。輸入「`**分類：需求待釐清**` 換行 `**釐清完成：不需重派**`」（或半形冒號 `**釐清完成:** 不需重派`）→ needs_clarify 為假、clarify_note 為空、no_redispatch 為假 → redo_next（:178-181）在無其他略過條件時回傳該 ID，已裁決「不需重派」的任務仍派給 swe。改動前此輸入維持待釐清、不派 dev。修正：兩者共用同一比對式，並補「不需重派」各格式的測試。
- scripts/lib-roles.sh｜實作缺陷｜分類行接受清單前綴 `- `，釐清完成行不接受（:156）。輸入「`- **分類：需求待釐清**` 換行 `- **釐清完成：** 2026-12-25 PM —— 不需重派：理由`」→ needs_clarify 恆為真，pump.sh:259-260 持續推 PM 釐清（間隔參數 1800），不會解除。修正：釐清完成行同樣接受 `(- )?`（needs_clarify 與 clarify_note 一併改）。

兩個檔案的 diff 已讀完。SA-119 的分類行格式（docs/acceptance/SA-119.md:50）可被新比對式認得，commit 宣稱的目的已達成；失敗原因是釐清完成行的處理前後不一致。以上結論來自閱讀程式與比對式，本 review 無法執行指令，未實跑測試。

**備註：**
- scripts/py/work_audit.py:904-906 仍用舊比對式。SA-119 格式在 pump.sh 歸 PM，在 work_audit 仍歸 lead（Redo），與其 docstring「同 needs_clarify」不符。此歸屬在改動前即如此，建議同批修正。
- 新增的字元類 `[：:]` 在 C／POSIX locale 下只比對單一位元組，標準格式 `**分類：** 需求待釐清` 會漏判；舊的字面比對無此問題。lib-roles.sh 未固定 locale，未確認是否有呼叫端在 C locale 執行。建議改用 `(：|:)`。
