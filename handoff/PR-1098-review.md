**Task ID:** PR-1098-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-347 的 PR #1098（swe 分支 `SA-347-swe-20262770`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f9e6e03b23c8f0f49a9729d37fb9e09e7f53aafb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1098/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-347 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1098/PR.diff | 795／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1098/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1098/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f9e6e03b23c8f0f49a9729d37fb9e09e7f53aafb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1098-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f9e6e03b23c8f0f49a9729d37fb9e09e7f53aafb
**Review：** PASS

SA-347（PR #1098，批次 6：PreCompact hook）：三個呼叫處皆覆蓋（手動 `/compact`、自動壓縮、超限重送；子代理走自動路徑並攜帶 agent 欄位）。block / exit 2 與 onFailure: "block" 時不壓縮、純文字併入摘要指示且上限 10,000 字元、JSON 物件不併入、matcher 比對 trigger；自動壓縮被擋下保留完整歷史並送主請求且不計入反覆壓縮，超限重送被擋下以 "Prompt is too long" 結束，無對話時先回 "No messages to compact" 且不執行 hook。docs/usage.md 已增 PreCompact 事件、超時與操作說明；docs/notes/swe/SA-347.md 補實作筆記。測試：sa347_precompact_hook.rs 端到端、hook/pre_compact/tests.rs 判定單元、sa347_subagent_compact.rs t12；d201 事件清單已更新。同 head 的 CI 已回報 sa347_ 97、d201_ 9、sa346_ 115、oh-my-moda-hooks --lib 224、config 1278、agent 1646 全部通過，不以測試結果列為 FAIL。

**備註：**
- AutoCompactTurn.notes 的重複訊息去重是隨 AgenticLoop 存活（跨迴合），較「同一回合」要求更嚴格，不列為缺陷。
- docs/usage.md:4688 的 "private-key" 疑似憑證不在本 diff 變更範圍內，非本 PR 引入。
