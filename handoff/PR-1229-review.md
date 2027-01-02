**Task ID:** PR-1229-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-420 的 PR #1229（swe 分支 `SA-420-swe-20263003`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 41603966bcd1f37e18b5a230b501ce524a48faab
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-420 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/PR.part-01.diff | 2074／59 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1229/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `41603966bcd1f37e18b5a230b501ce524a48faab`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1229-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 41603966bcd1f37e18b5a230b501ce524a48faab
**Review：** PASS

判定摘要：已逐檔讀完 PR.part-00.diff 與 PR.part-01.diff，並核對 checks.md、files.txt、SA-420-merge-platform.md 與 REQ-406／REQ-407。自動檢查無例外：無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無對 scripts／hooks／.claude／.github／AGENTS.md 的改動、無憑證；docs/notes/swe/SA-420.md 為任務筆記，屬允許範圍。31 個改動檔皆屬 SA-420 範圍：background 共用註冊（jobs／notice／context／mod）、TaskStop 工具（task_stop.rs＋tool 註冊）、`/tasks` 併入 jobs 註冊表、`SubagentRunGuard::drop` 改呼 `background::stop_owned_by_sync`、CLI 呼叫端改用 `background::*`（default.rs、background_review.rs、session_switch.rs）、loop_/background_notice.rs 改用 `background::take_for_model`。REQ 交叉核對：REQ-406／REQ-407 由 SA-420 負責「通用註冊與 TaskStop」（REQ-407 README 表格）；`TaskStop` 訊息格式 `{"message":"Successfully stopped task: <id> (<description>)","task_id":"<id>","task_type":"local_agent","command":"<description>"}` 與 CC 實測一致（FR-407-06）；子代理僅可停止自己啟動的項目（FR-407-12）；偽造 `</task-notification>` 等系統標籤經 `contain()` 跳脫（AC-407-09）。REQ-189／191／197／203 僅為既存註解，未變更行為。驗收條件：`SubagentRunGuard::drop` 經 `background::stop_owned_by_sync` 同時停止 `tasks::BACKGROUND_TASKS` 與 `jobs` 中該子代理擁有的項目；`Starter::Main` 不受影響；`module_lint` 已於 621c297f8b 修正；CI `quick_test ... stop_owned_by_sync` 於本 head 已 QUICK PASS（run 53215422317）。靜態審閱未發現可重現缺陷：無邏輯錯誤、無對使用者輸入的 panic／unwrap、無吞掉的錯誤、無刪除既有行為、無與任務無關的改動。

**備註：**
- PR.part-00.diff 檔尾於 background/tests.rs `wait_change_returns_when_one_job_ends` 斷行，內容於 PR.part-01.diff 第 1 行接續，兩檔合併即為完整 diff，不影響判讀。
- `TaskStop` 進入預設工具清單受 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 閘門，但 `get_tools_by_names` 始終可解析 `taskstop`；閘門僅針對預設註冊，非缺陷。
- `/tasks` 對 jobs 項目的停止回報為「正在停止中，未重複送出」（停止為非同步），屬設計取捨。
- `notice.rs` 通知目前不含 REQ-407 範例中的 `<tool-use-id>`／`<output-file>`／`<note>`，屬後續批次（REQ-407 建議批次 2～3），非本 PR 驗收條件；不列為 FAIL。
