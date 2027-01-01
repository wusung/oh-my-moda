**Task ID:** PR-1147-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-387 的 PR #1147（swe 分支 `D-387-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f6a3566eebb12e07524f546db605a9a60ab8795d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-387 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-387-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/PR.diff | 308／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f6a3566eebb12e07524f546db605a9a60ab8795d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1147-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f6a3566eebb12e07524f546db605a9a60ab8795d
**Review：** PASS

改動共 6 檔（+308/−3）：docs/notes/swe/D-387.md（新增 SWE 筆記）、docs/usage.md（一行說明）、oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs（核心：ask_user 第一分支由 `approved.as_ref().is_some_and(|l| l.always_ask)` 改為 `!self.hook_may_approve(call, approved.as_ref())`，使 `auto` 與 hook 共用判定）、oh-my-moda/crates/oh-my-moda-cli/tests/fixtures/d183_approver.py（APPROVER_BEHAVIOR 預設 allow，既存呼叫者行為不變）、oh-my-moda/crates/oh-my-moda-cli/tests/it/d387_auto_prompts.rs（新增，172 行）、oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs（註冊新模組與 TESTLIST 錨點）。

與驗收條件（D-387-merge-platform.md）對照：(1) `--permission-prompts auto` 不再核准工作目錄本身的刪除；關鍵刪除（CriticalRemoval／AlwaysAsk／always_ask）由使用者或 `--permission-prompt-tool` 核准，`hook_may_approve` 於此類目標回傳 false，走 `answer_always_ask`；(2) `auto` 與 hook 共用同一判定，一般刪除仍由 `auto` 核准（Target::Sub 對照於四種模式皆 removed）；(3) 無法判定目標的刪除行為不變（非關鍵刪除仍走 `answer_prompt`）；(4) 測試確實執行 `rm -rf`，`Case::new` 先斷言刪除目標與 HOME 都在測試暫存目錄內。本 PR 無 REQ 編號關聯，故無 requirements/sa 條文需核對（merge 單提及的 SA-346／REQ-309 為既有程式碼註解，非本 PR 需求）。檢查清單皆過：無 crates/ 外的 .rs、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源／策略路徑、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證（usage.md:4865 private-key 為既有內容，與本次約第 114 行之變更無關）、無與任務無關的改動。

CI：GitHub 紀錄顯示 PR #1147 當前 head f6a3566e check rollup conclusion SUCCESS；舊 CI NEWFAIL run 53028792672（active_registry 並行清理競態，該檔與 main 完全相同、與本任務無關）已於重推前以 quick_test.py 重驗 QUICK PASS run 53052231252，且同一 head CI 已顯示 PASS，依審查規則不得以此列為 FAIL 理由。PR 頭與 GitHub 實際 head（workaudit-gh.json）一致。

**備註：**
- D-387 筆記已將「目標無法判定的刪除（如 `rm -rf "$DIR"`）不算關鍵刪除，`auto` 照舊核准」列為已知未涵蓋範圍，屬設計取捨，非本 PR 缺陷。
- 本審查只負責判定，不合併；合併由 platform 依腳本或使用者在 GitHub 執行。
