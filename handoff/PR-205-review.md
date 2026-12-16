**Task ID:** PR-205-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-074 的 PR #205（swe 分支 `SA-074-swe-20261480`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0536b3fe72acc3b591180a0f8eee1a89df2a2d27
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-205/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-074 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-205/PR.diff | 69／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-205/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-205/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0536b3fe72acc3b591180a0f8eee1a89df2a2d27`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-205-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

本單僅一個任務 SA-074（PR #205）。靜態審查完畢，未發現明顯正確性錯誤、錯誤被吞沒、既有行為刪除、與任務無關的改動、備份／暫存檔、巢狀重複目錄、crates/ 外可編譯的 .rs 或憑證；未碰到 scripts／hooks／.claude／.github／AGENTS.md，也無資源類／策略面路徑。改動僅觸及 args.rs、default.rs、interactive.rs 與 docs/notes/swe/SA-074.md 筆記，皆屬本任務範圍。

核對如下。args.rs 新增 `--run` 長旗標（`-r` 已被 `--resume` 佔用，故 long-only，理由已於註解說明），符合 REQ-016 / FR-016-01。default.rs 將 `--print` 分支改為 `args.print && !args.run`，使 `--run` 優先於 `--print`，進入持續互動迴圈；未提供 `--run` 時 `--print` 仍為非互動單次執行並退出，符合 AC-016-02。interactive.rs 將輸入單元處理抽出為 `handle_input_line`（約 24 行 ≤ FN_MAX 100），`interactive_loop` 由現 289 行縮為約 275 行 ≤ 基準 289，module_lint 應為 SHRINK 而非新違規（MODULE-LINT OK）；`--run --print "test"` 僅顯示初始提示 `test` 而不提交給 agent，續以 `exit`/`quit`（或 `/exit`/`/quit`）優雅結束並回傳 exit code 0，符合 AC-016-01。觀察（不阻塞合併）：FR-016-03 的 `Ctrl+C` 優雅關閉並無新增訊號處理，維持既有行為（`/exit` 與 EOF 皆碼 0 退出），可由平台後續釐清。

**Head：** 0536b3fe72acc3b591180a0f8eee1a89df2a2d27
**Review：** PASS
