**Task ID:** PR-284-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-104 的 PR #284（swe 分支 `SA-104-swe-20261622`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 47d3db3f1575643c5a61c53a6bbf7808b4f330b0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/PR.diff | 339／34 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-284/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `47d3db3f1575643c5a61c53a6bbf7808b4f330b0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-284-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 47d3db3f1575643c5a61c53a6bbf7808b4f330b0
**Review：** FAIL
- SA-104｜實作缺陷｜`commands/background/mod.rs` 新增 `pub(crate) use {agents::run as agents_run, attach::run as attach_run, kill::run as kill_run, logs::run as logs_run, rm::run as rm_run}`、`pub(crate) use stop::run as stop_run`、`pub(crate) use respawn::run as respawn_run`，以無前綴路徑（`agents::run`、`stop::run`…）re-export。本 crate `edition = "2024"`，`use` 路徑相對於 crate root 解析（非當前模組），`crate::agents`、`crate::stop`、`crate::respawn`、`crate::kill`、`crate::logs`、`crate::rm`、`crate::attach` 均不存在於 crate root → rustc E0433 → `oh-my-moda-cli` 無法 `cargo check` / `cargo test --workspace`，與 CI run 50062642233 的 "build cargo test 失敗" 相符（即編譯失敗，非 sa201 偶發逾時；審查者「本地全通過」的說法無法從本 diff 重現）。同樣缺陷已存在於該檔第 13 行 `pub(crate) use store::{…}`（解析為不存在的 `crate::store`，基線本身亦不綠），本 PR 不僅未修正，更新增同類錯誤。建議改用 `self::` 前綴，例如 `pub(crate) use self::stop::run as stop_run;`。命令委派與 AC-104-01…06、NFR-104-02/03 行為本身與既有 `commands/background/*` 實作契合，錯誤路徑皆印明確錯誤並以 exit 1 結束，唯編譯不通，不得合併。
