**Task ID:** PR-1229-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-420 的 PR #1229（swe 分支 `SA-420-swe-20263003`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 621c297f8b43c9d5b7ab98342d888251c695d5b9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-420 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/PR.part-01.diff | 2010／59 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `621c297f8b43c9d5b7ab98342d888251c695d5b9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1229-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 621c297f8b43c9d5b7ab98342d888251c695d5b9
**Review：** FAIL

- SA-420｜實作缺陷｜子代理結束時不再停止其行程型背景命令（刪掉既有行為）：`oh-my-moda/crates/oh-my-moda-agent/src/tool/subagent_run.rs` 的 `SubagentRunGuard::drop` 由 `tasks::stop_subagent_tasks_sync(self.subagent_id)` 改為 `background::stop_owned_by_sync(self.subagent_id)`；`oh-my-moda/crates/oh-my-moda-agent/src/background/mod.rs` 的 `stop_owned_by_sync` 僅呼叫 `jobs::stop_owned_by_sync`，不 abort `tasks::BACKGROUND_TASKS` 中由該子代理啟動的背景 bash 命令。輸入／狀態：子代理啟動背景 bash 命令（starter＝Subagent(id)）後子代理結束、Drop guard 執行；錯誤結果：該行程型背景命令繼續執行，未被停止（既有行為會 abort）。違反 SA-191 子代理背景任務停止守護（B-7／T4）與 FR-407-10／FR-407-11（共用註冊與停止）。建議修正：`background::stop_owned_by_sync` 同時呼叫 `tasks::stop_subagent_tasks_sync(agent)`（同步 abort，不需要 runtime，可在 Drop guard 使用）。

**備註：**
- 其餘改動（background jobs／notice／context 共用註冊、TaskStop 工具與 6 測試、`/tasks` 併入非行程工作、sa017／d084 fixture 與 ALL_TOOLS、module_lint 行數修正至 agent.rs 799 行／stop_flow 31 行）符合 SA-420-merge-platform.md 驗收條件與 REQ-406／REQ-407 相關條文；未見 scripts／hooks／.claude／.github／AGENTS.md 改動、crates/ 外 .rs、備份暫存檔、巢狀重複目錄、憑證或衝突標記。
- 未以「測試會失敗」作為 FAIL 理由：repo 中無 run 53202145171 在 head 621c297f8b 的 CI 結果文件；背景 39／`/tasks` 16／TaskStop 6／sa017 20／d084 11 測試數未由本 review 獨立執行，以 GitHub quick_test／CI 結果為準。
- REQ-407 實測表記載 TaskStop 停止子代理後通知為 `… was stopped by Claude`，實作以 `StopReason::User` 產出「stopped by user」；屬用詞取捨，非驗收條件 exact match，不列為缺陷。
