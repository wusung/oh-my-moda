**Task ID:** PR-897-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-305 的 PR #897（swe 分支 `D-305-swe-20262524`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 412d98ddbe47f417ab17fc5626fc855014b20932
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-305 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-305-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/PR.part-04.diff | 1072／609 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-897/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `412d98ddbe47f417ab17fc5626fc855014b20932`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-897-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 412d98ddbe47f417ab17fc5626fc855014b20932
**Review：** PASS

PR #897（D-305，head 412d98ddbe47f417ab17fc5626fc855014b20932）將各 crate（agent、cli、config、mcp、model）的整合測試搬移到 tests/it/，合併為單一 `it` 執行檔（autotests = false），d194_expansion_limits 保留獨立執行檔（#[global_allocator]）。全部 5 份 diff、checks.md、files.txt 與合併單驗收條件已讀完。

判定：通過所有驗收條件。Cargo.toml 設定正確（autotests=false、[[test]] name="it" path="tests/it/main.rs」）；每個 tests/it/*.rs 均已在對應的 tests/it/main.rs 登記 `mod <名>;`（含 code_review_common、tool/、d106_support、d172_support 等子模組），未登記的檔不會靜默漏跑；isolated.rs 以 #[path] 交叉參考（agent/cli/model 指向 oh-my-moda-config），路徑正確。所有會改變環境變數／目前目錄／全域狀態的測試均在開頭加 isolated!()，測試名稱已改為含模組前綴的完整名稱（如 d220_find_removal::a06_removal_is_refused_before_it_runs），供 --exact 子行程重跑。CI（ci.yml、D-197.sh）與 ci-result.sh 解析器已同步改用 --test it，失敗測試鍵與合併前相同。module_lint.py 新增 unlisted_tests 檢查（tests/ 最上層不得有 .rs、tests/it/*.rs 須登記於 main.rs）並補上單元測試；AGENTS.md 已同步規範。搬移為純 rename，斷言與測試內容未變更，合併前後測試數量一致（2483 vs 2487，差額為 #[ignore] 與 tool:: 前綴重命名）。無明顯正確性 bug、無行為刪除、無與任務無關的改動、無憑證誤植（checks.md 列出的憑證為既存測試檔，非本 PR 新增）、無巢狀重複目錄、無備份暫存檔、無衝突標記。CI 判定由平台腳本另行執行，本審查不覆蓋 CI 結果。

**備註：**
- 本機 cargo test 的 3 個失敗（doctor_output_follows_format_rules、copies_of_the_state、fr_315_01_color_depth_follows_the_environment）與搬移無關，屬既知 flaky / 環境相關，PR 說明已註記。
- docs/notes/swe/D-305.md 記錄前一輪 CI FAIL 與根因教訓，屬文件，不影響程式碼判定。
