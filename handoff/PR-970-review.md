**Task ID:** PR-970-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-133 的 PR #970（swe 分支 `D-133-swe-20262603`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9c8b05a10b50c81f8ef989b3e38063d3c6d61001
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-970/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-133 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-133-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-970/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-970/PR.part-01.diff | 1262／78 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-970/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-970/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9c8b05a10b50c81f8ef989b3e38063d3c6d61001`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-970-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9c8b05a10b50c81f8ef989b3e38063d3c6d61001
**Review：** PASS

D-133（REQ-289 FR-289-05、AC-289-07）：`auto` 模式改依 Claude Code 判定順序。新增 `permission/auto_rules.rs`（過寬 allow 規則過濾）、`permission/auto_scope.rs`（符號連結與檔案指令範圍、auto 判定）；`permission.rs`、`protected.rs`、`tool_permission.rs`、`skill_call.rs` 的 Auto 分支已改為依 `decide_unmatched`/`auto_scope::unmatched` 與 `auto_scope::decision` 判定，唯讀/編輯直接放行，其餘送分類器；過寬規則在 Auto 模式先被 `without_broad_rules` 移除再判定。新增 d133_auto_order.rs 11 個測試並已跑過 CI（config permission 443、agent loop_ 108、cli d133_ 11、sa355_ 37、sa133_ 9、sa381_ 28、d249_ 40 均 0 失敗）；既有測試已按 D-133 說明改用仍會送分類器的指令（`touch` → `sh -c 'touch …'`），期待值不變；docs/usage.md 與 docs/notes/swe/D-133.md 已補文件。與 AC-289-07 a1～g1、c1～e6、f1～f2、g1 逐項對應，未發現可重現缺陷、未達成驗收條件、安全或資料遺失問題。

**備註：**
- checks.md 列出的 d119_classifier_context.rs:222 openai-key 為既存內容，本 PR diff 未觸及該行，不算本 PR 引入的憑證問題。
- D-133.md 已知差異：`Bash(fo*)` 在 CC 不生效，ommd 照第 7 點生效（測試 partial_and_path_programs 已註記）；工作目錄內的複合命令與重新導向仍送分類器，比 CC 嚴格，另案評估。
- `without_broad_rules` 於每次 gate_sync 會 clone Settings，屬效率取捨，非正確性缺陷。
