**Task ID:** PR-1244-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-415 的 PR #1244（swe 分支 `D-415-swe-20263104`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a681b059cfdd244fec81e4b4bc73039cfee18d73
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-415 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-415-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/PR.diff | 315／39 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a681b059cfdd244fec81e4b4bc73039cfee18d73`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1244-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a681b059cfdd244fec81e4b4bc73039cfee18d73
**Review：** PASS

D-415（PR #1244）完整讀畢：4 個 commit、7 個檔（315 新增／39 刪除），變更落在 docs 與 crates/ 三個 Rust crate，無 scripts／hooks／.claude／.github／AGENTS.md 變更，無資源類／策略面路徑，無巢狀重複目錄、備份暫存檔或衝突標記，未引入憑證。

判定依據：
1. REQ-175（已 Read oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md）：model_gate.rs 新增 `allowed` 閉包；reject 先比對 deniedModels（any-true-denies，deny 勝出，FR-175-06），再僅以第一個名稱（邏輯模型名、modelOverrides 映射前）比對 availableModels，符合 D-411 與 PM 2027-01-01 對允許／封鎖判定對象的裁決。
2. model_access.rs：gate 串接 with_allowed(settings.model_allowed)，允許清單把關應用於同一送出前閘門（涵蓋 --model、settings model.name、OMMD_MODEL 與別名、子代理、auto-mode、自訂供應商、--continue 等既有送出路徑）；未設 availableModels 時不限制，既有行為不變（FR-175-14）。
3. merge.rs：REQ-175 四鍵裁決獨立為 model_policy_decision，使 merge_and_validate 從 109 行縮減至 100 行上限以下，model_policy_decision 約 35 行，皆符合 module_lint 單一函式 100 行上限。D-168：managed 層存在但未設 enforce 時視為 false，file 層 availableModels 與 enforceAvailableModels 被忽略，預設模型不被攔截（AC-175-16）；managed availableModels 由 managed 直接裁決（D-415）。
4. 測試：d415_model_allowlist.rs 8 個 d415_ 測試，清單外 0 請求 vs 清單內有請求成對對照；依字母序註冊於 tests/it/main.rs；隔離 HOME、127.0.0.1 stub、假金鑰，不寫真實 /etc。CI 依合併單記載：d415_ 8 passed、d168_ 3 passed（D-168 失敗項已過）、oh-my-moda-config --lib 1374 passed、module_lint OK。評審未獨立重跑 CI，依評審規則不以「測試會失敗」作 FAIL 理由。

未發現明顯正確性 bug、對使用者輸入的 panic／unwrap、吞掉的錯誤、刪除既有行為或與任務無關的改動。

**備註：**
- docs/usage.md:4919 的 `CLAUDE_CODE_CLIENT_KEY` 為既有 mTLS 文件（佔位路徑，非實值憑證），不在本 PR 變更 hunks（本 PR 改 6654-6655 附近），非本 PR 缺陷，無需處理。
- 本評審僅判定 PR 內容；合併動作由 platform 以 pr-merge.sh／pr-land.sh 執行，本 tab 不 prompt 任何人。
