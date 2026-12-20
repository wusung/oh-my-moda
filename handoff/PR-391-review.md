**Task ID:** PR-391-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-094 的 PR #391（swe 分支 `SA-094-swe-20261577`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8c6636eebd99d5c79353073ebf01ce294c4918a1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-391/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-094 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-391/PR.diff | 390／421 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-391/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-391/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8c6636eebd99d5c79353073ebf01ce294c4918a1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-391-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8c6636eebd99d5c79353073ebf01ce294c4918a1
**Review：** PASS

SA-094（PR #391）：`ommd checkpoint create/list/restore` 改為磁碟持久化（`~/.moda/checkpoints/<uuid>.json`），修復 AC-074-01／AC-074-04 的不持久化缺陷。逐項核對 REQ-074 驗收條件：create 寫入快照並回傳「檢查點已建立：<UUID>」；list 讀取同一目錄，空目錄顯示「無檢查點」，有檢查點時列出 UUID／名稱／檔案數；restore 將內容寫回原路徑，不存在的 UUID 回「讀取檢查點 <uuid> 失敗：No such file or directory (os error 2)」並 exit 1；symlink/hard link restore 跳過並印出 skipped 警告；超過 100 個時回收最舊且保留每檔首份快照。寫入錯誤不靜默、結束碼非零，符合 NFR-074-03。

9 個單元測試皆以 tempdir 做為儲存目錄、不碰 HOME，涵蓋 create/list 往返、上限回收、首份快照保護、restore 寫入、symlink/hard link skipped、重建已刪除檔案、寫入錯誤回傳。自動檢查確認無巢狀重複目錄、備份／暫存檔、衝突標記、scripts／hooks／AGENTS.md 變更、憑證命中；args.rs 與 dispatch.rs 對 CheckpointArgs 與 run() 簽名對齊，dirs／serde_json 已列於 Cargo.toml；與 main 合併時誤蓋的非本任務程式碼（git_pr_flow、args 註解）已恢復，未計入本任務刪除。

未發現阻礙合併的正確性缺陷、既有行為刪除或與任務無關的改動。微觀察（非阻礙）：checkpoint list 依 created_at 由舊至新列印，舊主幹為「最新在前」；驗收腳本未規定順序，建議後續與 /rewind 選單保持一致時再調整。
