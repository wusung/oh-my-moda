**Task ID:** PR-590-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-210 的 PR #590（swe 分支 `SA-210-swe-20262165`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9be65f2eb8b654388730eab50f1250712790ecba
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-590/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-210 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-590/PR.diff | 154／42 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-590/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-590/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9be65f2eb8b654388730eab50f1250712790ecba`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-590-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

本審核唯讀、只判定，不合併；build／test／lint 由腳本另判，此處不代跑。核心修復正確：`goal_command.rs::repl_bottom_prompt` 恢復 `statusline::before_prompt(&agent)` 呼叫（worker 需 `Msg::Trigger { immediate: true }` 才會執行 statusLine 指令），可解決 sa096_statusline 四測試失敗；`interactive_loop` 已拆分至模組化 baseline 以下；`render.rs::input_prompt` 固定為 ASCII `"> "`；未改 scripts／hooks／.claude／.github／AGENTS.md，diff 中亦無憑證、備份暫存檔、巢狀重複目錄。

但兩項問題阻礙 PASS：

**Head：** 9be65f2eb8b654388730eab50f1250712790ecba
**Review：** FAIL
- SA-210｜實作缺陷｜PR 併入與任務無關的檔案 `handoff/D-102-swe-20262186.md`（D-102 分派單，assignee 為 `swe-20262186`，與 SA-210 statusline 修復無關），屬「與任務無關的改動／他人列混入本分支 commit」，須從分支移除後重推。
- SA-210｜需求待釐清｜REQ-207 對底部輸入列提示符自相矛盾：FR-207-03／AC-207-09 規定 `> `，而 FR-207-14／AC-207-14 與 2026-12-16 變更紀錄採 `❯ `；render.rs 硬編碼 `"> "`，SA-210.sh 與 session_name.rs 測試放寬為二者皆可，未釐清以哪者為準，且與 commit 訊息宣稱之「符合 2026-12-16 REQ-207 釐清」衝突，建議與 PM/lead 釐清後再合入（若以 `❯ ` 為準，render.rs 與兩處測試需改；若以 `> ` 為準，REQ-207 需修訂）。
