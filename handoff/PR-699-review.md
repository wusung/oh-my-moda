**Task ID:** PR-699-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-089 的 PR #699（swe 分支 `SA-089-swe-20262309`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 59378e4d3e943934aa36e2735ba56a25b013fb8b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-699/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-089 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-699/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-699/PR.part-01.diff | 1071／128 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-699/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-699/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `59378e4d3e943934aa36e2735ba56a25b013fb8b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-699-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 59378e4d3e943934aa36e2735ba56a25b013fb8b
**Review：** PASS

摘要：靜態審查兩份 diff 全文，並對照 REQ-069 的 FR-069-12～14、AC-069-10～13、D-170 與兩張交接單，未發現阻擋合併的缺陷。本審查沒有執行測試，測試結果以 CI 為準。

SA-089：會話以紀錄檔的 cwd 正規化後依路徑元件比對，`app-2` 不會誤刪；無法判定歸屬的會話在 `purge <路徑>` 下保留並列出數量與原因，`--all` 只刪 UUID 檔名的會話檔。刪除順序為計畫檔、逐字稿、紀錄檔，前面失敗時保留紀錄檔。會話或計畫目錄讀取失敗時，在刪除任何資料前以結束碼 1 停止。執行中的會話再次寫入時重建含 cwd 的紀錄檔，不寫回名稱、PR 與待辦；會話切換、fork 與待辦寫入的路徑未見衝突。

D-170：`--all -i` 逐條詢問後一次寫入，只移除答 y 的條目；全部拒絕時不寫檔、不備份。`--all -y` 仍走原本的清空流程。

補充輸出：`~/.ommd.json`、`trusted-folders` 與 usage-data 只印固定說明，不讀取內容，在計畫、`--dry-run` 與摘要都會出現。crates/ 外的兩個檔案是任務筆記與使用說明，與任務相關。

不阻擋合併的後續事項：AC-069-12 的自動測試使用管線輸入，需由 qa 在終端實測；`docs/usage.md` 的 SA-089、D-170 兩條已知限制需在 v0.11.0 出版時更新；`-i` 沒有計畫畫面，未清除的位置只出現在摘要。
