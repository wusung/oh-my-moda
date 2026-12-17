**Task ID:** PR-275-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-096 的 PR #275（swe 分支 `SA-096-swe-20261604`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-096 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/PR.diff | 343／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-275/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-275-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d
**Review：** FAIL

本 PR（SA-096，head 8aa5cf1d）僅新增 `/statusline` 子命令與 statusLine 設定寫入，未動 .rs 邏輯、scripts／hooks、備份暫存檔、巢狀目錄或憑證；diff 中的 `docs/notes/swe/SA-096.md` 為預期產出。判 FAIL 理由如下。

- SA-096｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-config/src/settings/statusline.rs` 與 `settings/statusline/tests.rs` 為新檔，但 `settings.rs` 無 `mod statusline` 宣告（現有 mod：context、sandbox、checkpoint、worktree、vim），Rust 不會編入這兩個檔：`StatusLineSettings` 永不被反序列化進設定（REQ-076 FR-076-01「於使用者級與專案級 settings 生效」未達成），其 unit test 亦絕不執行，與「cargo test 全過」不符；若在 settings.rs 宣告 mod，檔將由 1529 行增至 1530 行，超過 module_lint 基準線（僅能下修，不可調高），需另行讓出行數。
- SA-096｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 檔尾換行被移除（diff 顯示 `\ No newline at end of file`），違反 rustfmt `new_line_at_eof` 預設，極可能導致 module_lint／clippy 失敗，與本 PR「修正 CI lint FAIL」的目標相反。
- SA-096｜需求待釐清｜REQ-076 尚未實作 FR-076-02 stdin JSON 會話狀態傳遞、FR-076-04 事件觸發＋300ms debounce、FR-076-06 執行超時終止、FR-076-07 COLUMNS/LINES 注入、NFR-076-03 控制碼消毒；本 PR 僅完成設定寫入／刪除，核心 agent 迴圈整合未做，是否視為 REQ-076 完成需 lead／SA 釐清。
