**Task ID:** PR-261-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-085 的 PR #261（swe 分支 `SA-085-swe-20261577`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 30c9549228c01f225aaabba539bbe25097c8e19f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-261/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-085 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-261/PR.diff | 10／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-261/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-261/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `30c9549228c01f225aaabba539bbe25097c8e19f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-261-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 30c9549228c01f225aaabba539bbe25097c8e19f
**Review：** PASS

本 PR 僅新增 docs/notes/swe/SA-085.md「2026-12-17 swe-20261577 Redo」筆記（+10 行，純文件），未動 crates/ 程式碼，也未碰 scripts／hooks／.claude／.github／AGENTS.md。doctor 子命令程式碼（commands/doctor.rs、args.rs Commands::Doctor、app.rs 分派、commands/mod.rs 宣告、unit／整合測試）已於 SA-065 / PR #258 與 main 齊全，與 REQ-065（docs/requirements/sa/REQ-065-doctor-command.md、AC-065-01～04）一致，本輪 QA 退回歸因於部署 binary ommd @ 78bf1e5c 滯後於 doctor 併入 main，不屬程式缺陷，故本任務不額外改程式碼。自動檢查無巢狀重複目錄、無備份暫存檔、無衝突標記、無憑證；本機驗收 cargo check --workspace --tests 通過、doctor 單元 5/5、整合 4/4 全通過、tests/acceptance/SA-085.sh AC-065-01～04 4/4 PASS、exit 0。改動符合驗收條件與 REQ，無明顯正確性 bug，建議合入 main（部署後由 qa 重驗，PM 判定）。
