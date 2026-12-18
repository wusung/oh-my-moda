**Task ID:** PR-333-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-104 的 PR #333（swe 分支 `SA-104-swe-20261726`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8340b8195235d5700a61df828c3fb9608d086dc5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-333/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-333/PR.diff | 421／187 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-333/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-333/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8340b8195235d5700a61df828c3fb9608d086dc5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-333-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8340b8195235d5700a61df828c3fb9608d086dc5
**Review：** PASS

SA-104（PR #333）：已將 run_command 與 AFTER_LONG_HELP 遷出 app.rs/args.rs 進入 commands/dispatch.rs 與 args/help.rs（消除 module_lint 行數違規），並新增 agents/attach/logs/stop/kill/rm/respawn 頂層子命令：args.rs Commands 列舉已依字母序補齊、commands/mod.rs 模組註冊字母序、dispatch.rs match 分支詳盡（含 Recap）；各子命令僅做分派，領域邏輯在 commands::background，符合 REQ-104 FR-104-01..06 與 AC-104-01..06。NFR-104-02（不存在會話回報明確錯誤並非零結束）於 tests/agents.rs 以 attach/logs/stop/kill/rm 缺席會話（stderr 含「not found」並結束非零）與 respawn 無 id 時空存（stderr 含「No background sessions to respawn」並結束非零）斷言；agents 空存回傳 0 並印出「No background sessions.」，--help 曝光全部新子命令。未刪除既有行為（run_command/AFTER_LONG_HELP 內容遷移不變）、未碰 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證；checks.md 自動檢查項目皆無異常，亦無資源／策略面路徑，可依腳本以 merge commit 併入 main。

補充觀察（非本 PR 新缺陷，與主分支既有狀態一致）：dispatch.rs Mcp 分支與 main app.rs 同樣在區塊臂後未加逗號；tests/agents.rs 的 `mod common;` 與主分支既有測試（如 background_mode.rs）同樣參照 repo 中不存在的 common 模組，編譯／測試通過與否由合併守則 CI 腳本另行判定。
