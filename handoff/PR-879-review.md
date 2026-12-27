**Task ID:** PR-879-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-175 的 PR #879（swe 分支 `D-175-swe-20262501`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fdf8684066c2c2a5ed0292af8f3ae33970c8b50b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-879/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-175 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-175-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-879/PR.diff | 391／30 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-879/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-879/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fdf8684066c2c2a5ed0292af8f3ae33970c8b50b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-879-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** fdf8684066c2c2a5ed0292af8f3ae33970c8b50b
**Review：** PASS

判定摘要：D-175（PR #879）僅改動 crates/oh-my-moda-config 與 docs/notes/swe/D-175.md，未觸及 scripts／hooks／.claude／.github／AGENTS.md、無 crates/ 外 .rs、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證，符合 checks.md 所有預檢項；REQ-173（mode/bypass 閘門）確實存在，註解引用正確。

核對驗收條件：
- any-true-wins 已擴展至 project/local/user/custom，managed 不受影響：eval_gate 先評估 managed，再由高到低反轉迭代 file_layers（LOW→HIGH 儲存，rev 後 HIGH→LOW），任一 On/Ambiguous 即啟用，source 鎖定於第一個命中層（managed > custom > local > project > user），Off/Absent 不解除已啟用的閘門（permission_gate.rs:92-131）。
- 全未設/全 false 時行為不變、無閘門警告（Off | Absent 不動作，permission_gate.rs:116）。
- eval_gates 在 merge_and_validate 之前呼叫，於 merge 取走各層前用各層原始設定評估（settings.rs:281；layer_merge.rs:327-334, 362-366）。
- 簽名改動（load_file_layers/merge_paths 回傳三元組）所有呼叫端已同步更新，共 10 處；http_hook/tests.rs 的 `.2` 為 FileLayer 四元組欄位，不受影響。
- 新增 12 個 D-175 測試（tests/permission_gate.rs:339-664），與筆記「23 passed」相符（本 tab 僅可讀，未自行執行 cargo test，以 CI 腳本判定為準）；module_lint baseline 未調高同樣以 CI 為準。

備註：
- docs/notes/swe/D-175.md 寫來源優先次序為「ommd.json > .claude/settings.json > .claude/settings.local.json > --settings」，與程式碼／candidate_settings_paths（custom `--settings` 最高優先序）相反；AC 只要求「source 指向最高優先序實際啟用的檔案」，未釐定次序，故不列為缺陷，建議順帶修正筆記。
- 本 tab 權限僅限 Read／Grep／Glob，cargo test 與 module_lint 未在本 tab 實測。
