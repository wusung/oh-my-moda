**Task ID:** PR-348-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-096 的 PR #348（swe 分支 `SA-096-swe-20261762`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dfbdfa2050e6aeb0e248feb0cb79e6879f71f3e7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-348/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-096 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-348/PR.diff | 6／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-348/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-348/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dfbdfa2050e6aeb0e248feb0cb79e6879f71f3e7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-348-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

已完成 Steps 1-4 複查：

- 自動檢查（checks.md）：無例外（無 crates/ 外部 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 變動、無憑證）。
- SA-096 / PR #348：diff 僅動 `crates/oh-my-moda-config/src/settings.rs`（+6/-6，淨行數為零，module_lint 基準線 1529 不變）。在 `Settings` 新增 `statusline: statusline::StatusLineSettings`，`#[serde(rename = "statusLine")]`、`#[serde(default)]`，並補 `Default`。子欄位（type/command/padding/refreshInterval/hideVimModeIndicator，camelCase）與 REQ-076 / FR-076-01 規定的 `statusLine` 區段完全對齊；`serde(default)` 與 `StatusLineSettings::default()` 使「未設定則停用」成立；`mod statusline;` 與模組 `StatusLineSettings`（Deserialize + Default）已於 worktree 中存在，編譯依賴滿足。未刪除既有行為、無與任務無關變動、無明顯正確性缺陷。
- cargo check / cargo test / module_lint 之通過，由合併腳本另行判定；此處僅判定變動內容正確，符合驗收條件。

**Head：** dfbdfa2050e6aeb0e248feb0cb79e6879f71f3e7
**Review：** PASS
