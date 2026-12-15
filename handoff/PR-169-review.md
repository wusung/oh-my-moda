**Task ID:** PR-169-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 CC-ALLTOOLS 的 PR #169（swe 分支 `CC-ALLTOOLS-qa-acceptance-sh`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cb3a4dada281ef4b7314fcee3bf3e3368de21e72
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-169/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| CC-ALLTOOLS | /home/ubuntu/Workspace/oh-my-moda/handoff/CC-ALLTOOLS-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-169/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-169/PR.part-01.diff | 958／216 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-169/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-169/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cb3a4dada281ef4b7314fcee3bf3e3368de21e72`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-169-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cb3a4dada281ef4b7314fcee3bf3e3368de21e72
**Review：** FAIL

- CC-ALLTOOLS｜實作缺陷｜PR 夾雜大量非 CC-ALLTOOLS 的其他任務異動：docs/qa/D-020.md、docs/qa/SA-070.md、docs/test-reports/D-020.md、docs/test-reports/SA-070.md、docs/usage.md、docs/bootstrap/ommd-watch.md、docs/releases/next.md、以及 30 多張 handoff／合併單／收尾單（PR-108/PR-111/PR-141/PR-156/PR-158/PR-160/PR-161/PR-162/PR-163/PR-164-review、MAIN-SYNC-FAIL、MERGE-UNKNOWN、RELEASE-PLAN、SA-048/SA-058/SA-070/SA-073/SA-172/SA-175/SA-201/SA-206/SA-208/SA-213/SA-221/SA-245 等）、oh-my-moda/docs/acceptance/SA-206-swe-ommd-task-mismatch-defect.md（PM 判定）、oh-my-moda/docs/requirements/backlog.md（SA-206 Deployed→Done）。違反「只修本任務的問題」與「與任務無關的改動」檢查；分支基於未與 origin/main 同步的本機 main（MAIN-SYNC-FAIL），merge commit 將他任務變更混入 CC-ALLTOOLS 分支。參見 SA-073 PR #164 相同缺陷（PR-164-review，Review FAIL），修正方式為退回原分支移除無關改動後重推。

CC-ALLTOOLS 本身的程式碼（args.rs、main.rs、tests.rs、scripts/py/cc-alltools.py、docs/notes/swe/CC-ALLTOOLS.md）實作 REQ-250 AC-250-R04 --tools 未知工具名 fail-closed 正確：validate_tools_arg 在 main.rs 於首次模型呼叫前檢查，未知工具名 exit 2 且 stderr 列出有效名稱；cargo check/test 通過。唯因分支被非 CC-ALLTOOLS 文件污染，需退回原分支移除無關改動後重推重新 review。CI build／test／lint 與 merge-guard 由腳本另行判定，不併入本判定。
