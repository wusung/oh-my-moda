**Task ID:** PR-275-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-096 的 PR #275（swe 分支 `SA-096-swe-20261604`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 07bbaff34b3fa8539dc31031c64e23ecc251c1b4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-096 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/PR.diff | 310／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `07bbaff34b3fa8539dc31031c64e23ecc251c1b4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-275-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 07bbaff34b3fa8539dc31031c64e23ecc251c1b4
**Review：** PASS

SA-096（PR #275）實作 Status line（REQ-076）：新增 `ommd statusline` 子命令（app.rs／args.rs／commands/mod.rs／commands/statusline.rs）與 `statusLine` 設定區段（settings.rs／settings/statusline.rs），並附對應單元測試。逐檔讀完完整 diff（310 行全為新增，未刪除既有行為）：
- 設定區段齊全：type、command、padding、refreshInterval、hideVimModeIndicator 均可選、serde default，JSON 鍵為 camelCase，`effective_refresh_interval()` 最小值為 1（符合 FR-076-01、NFR-076-04）。
- CLI 端 `/statusline <描述>` 產生 statusline.sh 腳本並寫入 settings 的 `statusLine`；`delete|clear|remove` 移除區段與腳本（符合 FR-076-05）。
- 與 main 的衝突已於 worktree 以 `git merge main` 解決（checkpoint 與 statusline 並存），PR 可合併；未動既有 Rust 原始碼，未改 scripts／hooks／.claude／.github／AGENTS.md，無巢狀重複目錄、備份暫存檔、衝突標記或憑證。
- 自動檢查（checks.md）無阻塞項目；docs/notes/swe/SA-096.md 僅為 swe 筆記，不參與編譯。

合併單宣稱的本機驗證（cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast TEST_EXIT=0；module_lint LINT_EXIT=0）未在本 tab 獨立重跑，以合併單記錄與本次 diff 審查為判定基礎。

建議 PASS，由 platform 以 merge commit 合入 main。
