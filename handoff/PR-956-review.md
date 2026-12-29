**Task ID:** PR-956-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-119 的 PR #956（swe 分支 `D-119-swe-20262578`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2fff09834f809d4cbc59c2a6d33a4e64fa42a749
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-119 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-119-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/PR.diff | 901／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-956/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2fff09834f809d4cbc59c2a6d33a4e64fa42a749`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-956-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2fff09834f809d4cbc59c2a6d33a4e64fa42a749
**Review：** PASS

判定摘要：D-119（PR #956）將 auto mode 分類器 prompt 增加近期使用者對話脈絡（最新 5 則、JSON 編碼並手動轉義 `<` 為 `\u003c`、遮罩先於截斷、總長 2000 字元）與生效 autoMode 四類規則（environment／allow／soft_deny／hard_deny，hard_deny 優先於 allow，$defaults 已透過 effective() 展開、不送未展開值）。機密遮罩統一用既有 `api_error::redact`（`[redacted]`，與 api_error 一致；新增 KEY_IS_VALUE 規則處理 `<鍵名> is <值>`，token 不列入名單避免誤判 `Bearer token is missing`）。`render_args` 同樣轉義 `<`，防止 `</arguments>` 跳出參數區塊。稽核行 `classifier_request_` 僅寫 debug sink（`--debug-file`），不寫 stdout/stderr；分類器失敗 fail-closed，使用者仍看見失敗訊息。所有簽名變更（`Classifier::classify`、`classifier_gate`/`classifier_gate_inner`、`build_classifier_prompt`、`recent_user_context`）的呼叫站均已同步更新（classifier.rs、skill_call.rs、classifier/attempt/tests.rs、classifier/tests.rs、classifier/prompt/tests.rs）。d044 防護測試改為斷言使用者設定與 --settings 規則的四類標記全達分類器，專案規則（.claude/settings*.json）在 trusted 與 untrusted 皆不外洩。d226 時序缺陷：在迴圈停止後補執行一個會話（echo hi），再斷言登記檔已移除。

自動檢查（checks.md）：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源類／策略路徑；列出的兩處「openai-key」（classifier/prompt/tests.rs:131、d119_classifier_context.rs:221）皆為測試用假金鑰（sk-TESTONLY…／sk-fake…），非實際憑證，不列為問題。

驗收條件（依 D-119-merge-platform.md）：module_lint OK（baseline 未調高）；GitHub quick_test oh-my-moda-cli d044_ 4 passed（run 52449469084）、d119_ 5 passed（run 52449811576）、d226_ 28 passed（run 52458009063）。以上 CI 結果以合併單記錄的 run 號為準；本 tab 僅審查、不重跑 CI。

備註：
- d044_project_rules.rs 檔頭註解仍寫「撤回後分類器請求中不得出現任何規則標記」，與新斷言（使用者／--settings 規則必須達分類器）略有出入，僅為文件小錯，不影響判定。
- render_recent_context 總長度不含 JSON 編碼開銷，為設計取捨，非缺陷。
