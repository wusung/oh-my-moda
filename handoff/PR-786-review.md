**Task ID:** PR-786-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #786（swe 分支 `D-187-swe-20262390`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 84f11ea41ed4b4960a1887fa08b7e97e24c1be8c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-786/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-786/PR.diff | 762／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-786/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-786/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `84f11ea41ed4b4960a1887fa08b7e97e24c1be8c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-786-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 84f11ea41ed4b4960a1887fa08b7e97e24c1be8c
**Review：** FAIL
- D-187｜需求待釐清｜本 PR 使 ommd 行程 non-dumpable，其他行程即無法讀取其 `/proc/<pid>/cwd`、`exe`、`fd`。`scripts/py/tmp_gc.py:14` 與 `scripts/wt-cleanup.sh:58` 以 cwd／exe／fd 判斷目錄是否使用中，執行中的 v0.12 ommd 所在目錄會被判為未使用而可能遭清除。PR 說明已「回報 lead」但未處理（腳本未改，僅於 docs/usage.md 記為副作用）。需 lead 裁決：擴充本 PR 一併修正腳本的偵測方式，或接受此風險並另立任務追蹤。

審查範圍：依 PR 說明、commit 目的與 PR.diff 全部 11 檔審閱；本審查為只讀，未執行測試（CI 由腳本判定）。未找到 REQ 編號，略過 docs/requirements/sa 的 Grep。D-187-merge-platform.md 無獨立可核對的驗收條件清單，改以 PR 說明的「改動」與「不是安全邊界」段落為準。

已核對、未發現實作缺陷：`proc_privacy::protect()` 置於 `main` 首行，失敗僅印一行警告（不含變數值）；`mount_by_statx` 與 `mount_by_handle` 的錯誤判讀與 EOVERFLOW 處理正確；`identity.rs` 僅改註解，邏輯未變；seccomp 測試的 BPF 跳轉位移正確；`docs/usage.md` 的限制與副作用與程式行為一致。

非阻擋項（不列為任務問題）：(1) 版本邊界不一致：PR 說明與 `docs/notes/swe/D-187.md` 寫 5.13，`mount_check.rs:101` 寫 5.14；(2) `node()` 以 `?` 傳遞 `mount_by_statx` 的錯誤，Linux 4.11 之前的核心回 ENOSYS 時不會退回 `mount_by_handle`，沙箱會拒絕所有命令（此前讀 fdinfo 的版本在該核心可運作），此為舊核心相容性退化，建議於後續修正。
