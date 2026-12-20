**Task ID:** PR-512-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-071 的 PR #512（swe 分支 `D-071-swe-20262002`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 999db91e007ad376b224115a3210cd5f1f627b9c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-071 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-071-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/PR.diff | 271／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `999db91e007ad376b224115a3210cd5f1f627b9c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-512-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 999db91e007ad376b224115a3210cd5f1f627b9c
**Review：** PASS

D-071 的改動逐條符合驗收條件 (a)～(f) 與新增條件（supervisor 不是 leader 時停止整個群組）。terminate() 先檢查 status／exit_code，再用 same_process 核對 starttime（舊紀錄改核對 exe）。只有 getpgid(pid) 等於紀錄的 pgid、大於 1、且不是自身群組時才送 killpg，修正了上一輪 FAIL 指出的「daemonize setsid 後再 fork，supervisor 不是 leader」問題。wait_gone 改用身分判斷，避免 pid 重用時一直等到逾時。live_status／is_alive 改走 same_process。pid_start 加了 serde(default)，所有建構處都用 ..Default::default()，編譯不受影響。parse_starttime 從最後一個 ')' 之後取第 20 個欄位，對應 stat 第 22 欄，用 ? 與 ok() 處理錯誤，沒有 unwrap。新增的 non_leader_supervisor_stops_whole_group 與 foreign_group_is_not_signalled 重現了正式環境的程序拓樸。改動的檔案只有 background/ 模組與 docs/notes/swe/D-071.md，沒有動到 scripts／hooks，也沒有無關改動或憑證。不擋合併的觀察：沒有 pid_start 的舊紀錄要靠 /proc/<pid>/exe 核對；升級後如果舊的 ommd 執行檔被替換，exe 會顯示「(deleted)」，canonicalize 會失敗。這時升級前仍在跑的背景會話會被判定為 exited，stop 不會送訊號，必須手動清理。這是一次性的過渡情況，而且偏向不誤殺，可以視需要另開單處理。
