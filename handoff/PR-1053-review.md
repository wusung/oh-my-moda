**Task ID:** PR-1053-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-336 的 PR #1053（swe 分支 `D-336-swe-20262715`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 050762def53d40536d5723b6d5afb4b85fc325a5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-336 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-336-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/PR.diff | 430／87 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1053/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `050762def53d40536d5723b6d5afb4b85fc325a5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1053-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 050762def53d40536d5723b6d5afb4b85fc325a5
**Review：** PASS

判定摘要：D-336（PR #1053）僅更動送給模型的文字，未改工具參數與執行邏輯。全部 41 個檔中，系統提示（core_system_prompt、tool_usage_policy、git_pr_flow、environment_injection、code_conventions/prompt、subagent/builtin、agent，以及 loop_/auto_compact 可見性）與內建工具說明（read/edit/write/bash/about/todo/agent/enter_plan_mode/exit_plan_mode/enter_worktree_tool/webfetch/sendmessage/grep/glob）已依 D-336-prompt-text.md 定稿改寫；所有 `REQ-`/`D-`/`SA-` 內部標題已從送模型文字移除（NFR-237-04），子代理後綴改為英文，todowrite 說明與 git/force-push 措詞已依 REQ-241 廢止與 REQ-243 PM 裁決調整。與此 PR 同步更新的單元測試與驗收腳本（SA-095、D-050、D-085、SA-251、SA-253、cli sa351）與新文字一致；SA-238.sh 未依賴舊標題，不受影響。基準上 `migrate::background_disabled()`、`bare` 欄位、`pub mod loop_`、`tool_usage_policy()` 唯一呼叫處（agent.rs:609）皆已存在，新簽章可編譯；分支內 CI 已有多組 `--lib` 與 cli 測試綠燈。未發現可重現的正確性缺陷、刪除既有行為、與任務無關改動、備份／暫存檔、巢狀重複目錄、crates/ 外不可編譯的 .rs 或憑證；自動檢查列出的各項（無巢狀目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源策略路徑、無憑證）亦屬實。

備註：
- git_pr_flow/tests.rs 兩條測試註解與內容略有出入（`git_pr_flow_refuses_force_push` 註解仍寫「refuse」，斷言已改為 warn；`git_pr_flow_suggests_review_before_commit` 註解引用 FR-243-02，實際檢查的是 FR-243-01 偵檢）。僅為註解文字，不影響行為，建議 lead 下一輪順帶修。
- docs/acceptance/SA-251.md、SA-253.md 的實測記錄仍敘述舊行為（AC-241-03 主動建議標記完成；force push 須「Refuse」），與本 PR 同步更新的 .sh 腳本及 requirements/sa 定稿不一致。屬文件遺留，不影響本 PR 驗收。
- 驗收腳本（D-050.sh、D-085.sh、SA-095.sh、SA-251.sh、SA-253.sh）於分支內未實際執行（PR 說明已註記）；CI 綠燈僅涵蓋單元測試，驗收腳本結果以部署後實測為準。
