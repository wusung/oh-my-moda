**Task ID:** PR-1081-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-148 的 PR #1081（swe 分支 `SA-148-swe-20262753`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b762105c3188d9e1b17a3943b9d7b99f691d2178
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1081/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-148 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-148-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1081/PR.diff | 257／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1081/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1081/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b762105c3188d9e1b17a3943b9d7b99f691d2178`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1081-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b762105c3188d9e1b17a3943b9d7b99f691d2178
**Review：** PASS

SA-148（REQ-139）：`ommd plugin list` 在載入外掛後，對 plugin.json 中格式錯誤的說明性欄位印出 `Note: ignored malformed field in <檔案>: <原因>`；判定標準與 `plugin validate` 共用 `field_error`（manifest.rs:98），提示只帶欄位名與型別類別，不帶欄位值；涵蓋 `$schema`、`author`、`description`、`displayName`、`homepage`、`keywords`、`license`、`repository`、`version` 九個欄位；`skills`/`hooks` 與未知欄位不提示；`validate` 輸出、現有輸出行與結束碼皆不變（NFR-139-03）。符合 AC-139-01～04 與 AC-139-06；AC-139-05（`/plugin` 與 `plugin list` 跨介面一致性）與 FR-139-02 歸 SA-147，已列於 merge 單範圍外，非本 PR 缺陷。單元測試 6 筆（manifest_notes/tests.rs）與整合測試 3 筆（tests/it/sa148_plugin_manifest_notes.rs）於同 head 通過（PR 說明所列 run），未發現正確性缺陷、未刪除既有行為、亦無與任務無關的改動、無 scripts/hooks 變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證問題。

**備註：**
- `/plugin` TUI 提示與 AC-139-05 跨介面一致性不在本 PR 範圍（SA-147），視為已知範圍切分，非缺陷。
- CI build/test/lint 與 merge-guard 的合入判定由腳本另行執行；本單僅負責 review 內容正確性，不覆蓋 CI 結果本身。
