**Task ID:** PR-696-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-135 的 PR #696（swe 分支 `D-135-swe-20262304`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fc9e052ad700a6b1cf65bc7c981e53cc8f256e00
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-696/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-135 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-135-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-696/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-696/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-696/PR.part-02.diff | 3156／59 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-696/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-696/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fc9e052ad700a6b1cf65bc7c981e53cc8f256e00`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-696-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fc9e052ad700a6b1cf65bc7c981e53cc8f256e00
**Review：** PASS

摘要：靜態審查，三份 diff 全部讀完，沒有執行測試。上一輪退回的問題已修正：REQ-289 f-1 表列的寫法回 `CriticalRemoval`，其餘含變數或命令替換的刪除目標回 `UnknownRemoval`，照一般規則判定，符合 REQ-153 FR-153-26 與 AC-153-12。`decide()` 在 deny、ask 之後、allow 之前套用判定；Plan、Auto、BypassPermissions 走原流程。scratchpad 免詢問不會蓋過判定。AC-289-09 的 f-1 與 f-3 巢狀部分都有對應的單元測試。

改動範圍：`scripts/module-baseline.json` 只把 `loop_.rs` 基準由 1136 下修為 1130；`docs/usage.md` 與筆記屬本任務。沒有發現無關改動。

PR 說明列出的條文未明寫處理，可接受。其中只有 `build/$D/tmp` 判為無法判斷，比 f-1 第三列的字面寬；變數為空時目標是 `build//tmp`，不會到達根目錄第一層，與該列的理由（變數為空時刪到 `/mnt`）一致。其餘為從嚴，或與 REQ-289 G 段實測相同。

不阻擋合併的觀察：`protected/command.rs` 的 `change_dir()` 遇到不存在的目錄會同時保留變更前後的位置。同一個命令以 `;` 或換行連續 `cd` 到多個名稱不同且不存在的相對目錄時，候選目錄數每次約加倍（約 20 個就達百萬筆），判定可能卡住。一般命令不會這樣寫，且不會造成誤放行；建議另案加上數量上限，超過時視為目錄未知。此點由讀碼推得，未實測。
