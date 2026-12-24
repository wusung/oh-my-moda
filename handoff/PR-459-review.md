**Task ID:** PR-459-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-051 的 PR #459（swe 分支 `D-051-swe-20261919`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 01c0de7704b8e00a624c77a1d75ecc375abd1dc2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-459/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-051 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-051-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-459/PR.diff | 251／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-459/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-459/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `01c0de7704b8e00a624c77a1d75ecc375abd1dc2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-459-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 01c0de7704b8e00a624c77a1d75ecc375abd1dc2
**Review：** PASS

D-051 改動限於 bash tool 呼叫點、新增 proc_group.rs 與回歸測試，沒有無關檔案，也沒有動到 scripts／hooks、沒有憑證或暫存檔。Unix 在 spawn 前呼叫 process_group(0)，逾時或 I/O 錯誤時先 killpg(SIGTERM)，等 2 秒（期間以 try_wait 回收 sh，避免殭屍讓 killpg(pgid,0) 一直成功），之後 killpg(SIGKILL) 再 wait；future 被 drop 時 TreeGuard 只送 SIGKILL、不阻塞；正常完成時 disarm，不會殺掉已脫離管線的背景程序。原本的行為都保留：stdin 為 null（與 tokio output() 預設一致）、移除敏感環境變數、注入 OMMD_SCRATCHPAD_DIR、逾時錯誤仍轉自 Elapsed、輸出 JSON 欄位不變。libc 與 tempfile 已列在 crate 依賴中，Windows 走 taskkill /T /F 並以 cfg 隔開。回歸測試以 pid 檔加 kill(pid,0)＝ESRCH 驗證孫程序已不存在，並附 Cleanup 防止留下孤兒程序。次要觀察，不影響判定：子程序在獨立的程序群組執行後，讀 /dev/tty 的互動式指令會被 SIGTTIN 停住，直到逾時；Drop 的 SIGKILL 在 terminate 中途被取消時，理論上有極小的 pgid 重用窗口。
