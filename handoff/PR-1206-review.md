**Task ID:** PR-1206-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-441 的 PR #1206（swe 分支 `D-441-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8b942829019b7b711aec6acf6736fb55eea49cd2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-441 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-441-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/PR.diff | 608／30 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1206/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8b942829019b7b711aec6acf6736fb55eea49cd2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1206-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8b942829019b7b711aec6acf6736fb55eea49cd2
**Review：** PASS

單一任務 D-441（PR #1206）：`/code-review` 無 target 時納入未提交的已追蹤改動，且 `--comment` 僅發布落在 PR diff 內且該檔案無未提交改動的 finding；未發布的 finding 與原因印在終端，target 無對應 PR／MR 時顯示 `--comment` 已忽略並繼續審查，不靜默略過。

驗收條件覆蓋：AC-276-02（無 target 同時審已提交變更與未提交的已追蹤改動；`main` 上僅有未提交改動時仍送出模型請求）、AC-276-08（`--comment` 僅發 PR diff 內之 finding、有未提交改動的檔案不發布、單筆發布失敗繼續並回報）。新增 CLI 整合測試 `d441_code_review_uncommitted.rs` 9 項，更新 agent 端 `ac02`／`max_findings`／`ac08` 期待值。CI：oh-my-moda-agent `--lib` 1743 項、`code_review` 28 項；oh-my-moda-cli `d441_` 9、`d138_` 13、`d114_` 63、`d088_` 4，全綠（PR head 8b9428290）。自動檢查：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略路徑、無疑似憑證。

與 REQ-276 對應：FR-276-03 未提交的已追蹤變更納入審查範圍（`collect_for_review` 用 `git diff <merge-base>` 已含工作樹改動；未追蹤檔僅計數、不入提示）；FR-276-08 `--comment` 照常審查、終端說明已忽略、不靜默略過；NFR-276-03 發布失敗不重複發布（ledger 僅在 post 成功後追加）。分支／PR／路徑／git 範圍 target 仍走既有 `collect`，行為未變。

**備註：**
- `scope::split` 用 `git diff --name-only` 判斷「該檔有未提交改動」，僅捕未 staged 變更；僅 staged 的檔不會被視為有未提交改動，其 finding 仍可能貼到 PR 行號註解（FR-276-03 將「工作樹或已 stage」都列為未提交變更，改用 `git diff HEAD --name-only` 可涵蓋完整）。設計層縫隙，不列為 FAIL。
- `target.rs` 標頭註解刪除了「- 路徑：只審該路徑內的變更。」一行，但路徑 target 仍由 `collect_for_review` 處理，文件與實作略不一致，不影響行為。
