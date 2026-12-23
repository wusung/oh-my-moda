**Task ID:** PR-661-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-163 的 PR #661（swe 分支 `D-163-swe-20262273`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 238c69f0ee48ba763976010768fd4dba6e65bb37
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-661/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-163 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-163-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-661/PR.diff | 521／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-661/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-661/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `238c69f0ee48ba763976010768fd4dba6e65bb37`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-661-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 238c69f0ee48ba763976010768fd4dba6e65bb37
**Review：** PASS

摘要：依派工單 D-163-swe-20262273.md 的 AC 1～7 與 lead 裁決的做法核對 diff 與 worktree 原始碼，未發現阻擋合併的缺陷。本輪只讀程式碼，沒有執行測試；AC 7 的編譯與測試以 CI 為準。

互斥：動畫的「檢查提示＋輸出」與提示的「宣告等待＋清掉動畫」共用 `progress_line` 的 `LINE` 鎖，鎖不跨等待輸入、不跨 await。鎖順序固定為 `LINE` → stdout；提示回呼（固定底部區）在 `LINE` 鎖外執行；`select_menu` 等待按鍵時不持有 stdout 鎖。未見死結路徑。

停止與中斷：`Spinner` 的 drop 先設停止旗標再清除，`draw` 在鎖內重查旗標，之後不會再畫；沒有畫過就不輸出清除碼，非 TTY 與 `-p` 不受影響。`stop` 保留等待背景工作的 await。

範圍：7 個檔案都與任務相關；crates/ 外只有 docs/notes/swe/D-163.md，是派工單要求的筆記。

限制（不影響判定）：`d163_prompt_spinner` 在沒有 tmux 的環境會略過並顯示通過，swe 註明 CI 是否實際執行未確認，因此 CI 綠燈不能單獨當作畫面行為的證據。backlog 的 D-163 列因單行過長無法讀出，驗收條件以派工單為準。
