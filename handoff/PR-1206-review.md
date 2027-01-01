**Task ID:** PR-1206-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-441 的 PR #1206（swe 分支 `D-441-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 992ca7a8ff6bfd9deee349960d140ffffd0830c4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-441 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-441-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/PR.diff | 503／30 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `992ca7a8ff6bfd9deee349960d140ffffd0830c4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1206-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 992ca7a8ff6bfd9deee349960d140ffffd0830c4
**Review：** PASS

判定摘要：D-441（PR #1206）diff 與 REQ-276（FR-276-03、08）及合併單驗收條件已全部讀完並逐條對照，未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題。實作「`/code-review` 無 target 時納入未提交的已追蹤改動」：`collect_for_review` 用 `git diff <merge-base>` 比到工作樹，已提交與未提交的已追蹤改動一併納入；預設分支僅有未提交改動，或完全乾淨／只有未追蹤檔時，仍送出模型請求，輸出「沒有可審查的改動」並告知未追蹤檔數量與 `git add`，不顯示 `Code review found no issues.`。`--comment` 只發布落在 PR diff 內且該檔無未提交改動的 finding，其餘只印終端並註明原因（「該檔有未提交改動」「不在 PR diff 內」）；無對應 PR／MR 時照常審查並明確說明 `--comment` 已忽略，不靜默略過；單筆發布失敗續行並記入 failed，不中斷其他 finding。diff 取得加 `--no-textconv`（避免 textconv 執行），截斷時以 `unreviewed_files` 告知未審到檔案。測試方面新增 `d441_code_review_uncommitted.rs` 9 項（main 上未提交改動仍送審、未追蹤檔僅計數不入提示、feature 分支 已提交＋未提交、路徑 target／detached HEAD、textconv 不執行、untrusted filter 失敗、--fix 對未提交改動、--comment 僅發布 PR diff 內且無未提交改動的 finding、發布失敗續行），並更新 `code_review_command_test.rs`、`code_review_gh_test.rs` 與 `main.rs` 模組註冊。與 main 已無衝突（worktree 已 `git merge main` 解決 d420/sa415 模組宣告衝突）；合併單記載 d441_ 測試 9 項 QUICK PASS（GitHub run 53112807242）。本 tab 僅有 Read/Grep/Glob 權限，未自行執行 cargo test，上述以合併單所載 CI 結果與靜態 diff 審查為準。

**備註：**
- `main.rs` 衝突解決保留 `// d420`、`// sa415` 兩行註解，屬純註解，不影響編譯與行為。
- `scope.split` 以 `git diff --name-only HEAD` 判定檔案是否有未提交改動；無任何 commit 的空 repo 會使 `git diff HEAD` 失敗，此時全部 finding 皆標為不發布（原因：無法確認未提交改動），不靜默忽略。
- `scope.diff_lines` 自行解析 `diff --git` 與 `@@ -` 來對應 finding 行號，非經 git 輸出，極端情況（如檔案尾無換行）行號可能略有偏差，僅影響 --comment 發布範圍判斷，不影響審查本身。
- 文件層面小點（docs/notes/swe/D-441.md 為 swe 筆記、main.rs 的註解行）均非缺陷，不列為 FAIL。
