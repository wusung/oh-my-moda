**Task ID:** PR-404-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-030 的 PR #404（swe 分支 `D-030-swe-20261856`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 28097c3f7b43b750e40a77c90415293710339540
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-404/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-030 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-030-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-404/PR.diff | 56／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-404/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-404/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `28097c3f7b43b750e40a77c90415293710339540`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-404-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 28097c3f7b43b750e40a77c90415293710339540
**Review：** PASS

判定摘要：D-030 swe-ommd task/cwd 不匹配修正。新增 `--task <TASK_ID>` 旗標（args.rs）；`--session-id` 與 `fork_session` 路徑在寫入 session 記錄前以 `--task` 覆寫 task，並以 `validate_task_correspondence` fail-closed 驗證與 cwd 推導的 task 一致，不一致則 exit 2（app.rs）；session_task.rs 補 `cwd_task`/`compatible`/`validate` 三個單元測試；swe-ommd-start.sh/reload.sh/ensure.sh 啟動／重載／確認時皆傳入 `--task`。改動僅限 6 個任務相關檔案（56＋／12－）；無巢狀重複目錄、備份／暫存檔、衝突標記、憑證，亦未改 scripts/hooks 外的策略或資源路徑；PR 未引用 REQ 編號，無需另核需求文件。與驗收條件一致，未發現明顯正確性缺陷，判定 PASS。
