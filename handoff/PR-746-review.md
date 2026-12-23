**Task ID:** PR-746-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-216 的 PR #746（swe 分支 `D-216-swe-20262356`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 474605203415c3eb971d3c1774352c45a31052cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-746/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-216 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-216-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-746/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-746/PR.part-01.diff | 1194／101 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-746/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-746/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `474605203415c3eb971d3c1774352c45a31052cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-746-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 474605203415c3eb971d3c1774352c45a31052cf
**Review：** PASS

審查方式：讀完兩份 diff，並對照 REQ-315 FR-315-10、FR-315-11、AC-315-14、AC-315-15、任務交接單與 worktree 原始碼。本次只讀，沒有執行測試；測試結果引用 swe 的 Reply 與 PR 說明。

模式列（FR-315-10）：縮排、`⏵⏵`／`⏸`、manual 文字、單複數與 goal 接在最後都符合條文。每次重繪依 BUSY 與詢問狀態重新產生，開始詢問時一律重畫，回合結束時清除，不會殘留 `esc to interrupt`。`active_count` 不處理訊息佇列，兩個鎖先後取得、不重疊；Agent 工具以 Drop guard 標記結束，失敗與中斷也涵蓋。

API 錯誤（FR-315-11）：`error.message` 在截斷前由完整本文取出，`Display` 不變，因此 `-p` 的文字不變。先移除控制字元並遮蔽憑證，再截斷；除錯紀錄走同一條路徑。重試後放棄的錯誤仍可依型別取得；備援耗盡的錯誤沒有提供 source，既有的分類判斷不受影響。

範圍：`/model` 列表失敗仍印原文，交接單明定維持現有文字，不列為缺陷。`d215_tool_style.rs` 的修正不屬本任務功能，swe 記錄為依 lead 指示；只改測試，改為比對標記的完整內容，沒有放寬。驗收腳本同時接受新舊格式，沒有改 scripts、hooks。

合併前留意：swe 回報完整測試有 2 個失敗。`d215` 已在本 head 修正，swe 回報單獨連跑 20 次通過；`d198_queue::enter_updates_the_screen_quickly` 是高負載時的計時失敗，swe 回報重跑 6 次通過。以 CI 結果為準。
