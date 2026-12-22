**Task ID:** PR-654-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-155 的 PR #654（swe 分支 `D-155-swe-20262261`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1cbfe27afd668492dc591573fc128a79e110e702
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-155 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-155-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/PR.diff | 679／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1cbfe27afd668492dc591573fc128a79e110e702`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-654-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1cbfe27afd668492dc591573fc128a79e110e702
**Review：** PASS

審查方式為讀碼（diff 全文、`stdin_gate/prompt.rs`、`import.rs`、派工單、REQ-068、SA-088 驗收判定），未執行測試；測試數字為 swe 自述，以 CI 為準。

D-155：派工單列出的詢問（ultrareview 一處、purge 三處、import 兩處、auto-mode reset 一處）全部改用 `ask_line`，詢問文字都放在 `show` 內，逐項詢問每題各呼叫一次。`ask_line` 先移走既有輸入才印出詢問，出錯時不寫入 buf，因此 reset 與 ultrareview 忽略錯誤後仍以空字串視為拒絕。接受的答案、非終端行為、信任檔位置與格式都沒有變。PTY 測試涵蓋先輸入 y／yes、連續詢問、管線、EOF、Ctrl+C，並在執行前斷言 HOME 位於暫存目錄。

SA-088（派工單指示併入）：寫入前建立設定目錄，只在實際寫入時執行，dry-run 不受影響；摘要字樣為「略過（已存在）」，符合 AC-068-04。#2b、#4b 各有測試。

不影響判定的事項：`purge --all -i` 對 `~/.claude.json` 專案項目不詢問就移除，是既有行為，swe 已回報 lead，需另行處理。D-165 也改 `purge.rs`，後合入者若有衝突，須保留 `ask_line`。crates/ 外的兩個檔案是任務筆記，與任務相關。
