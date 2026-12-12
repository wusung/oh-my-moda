**Task ID:** PR-66-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-246 的 PR #66（swe 分支 `SA-246-swe-20261244`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a04a52ed42ac1705f371abec6ee7902dcd0fdd5d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-246 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/PR.diff | 140／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-66/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a04a52ed42ac1705f371abec6ee7902dcd0fdd5d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-66-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a04a52ed42ac1705f371abec6ee7902dcd0fdd5d
**Review：** FAIL
- SA-246｜實作缺陷｜`mod skip_ask;` 宣告寫在 `loop_/tests.rs`，但 `skip_ask.rs` 與 `tests.rs` 為同層（`loop_/skip_ask.rs`），編譯時會尋找不存在的 `loop_/tests/skip_ask.rs`，導致 `cargo build / cargo test` 失敗、5 筆新測試無法編譯；應在 `loop_.rs` 以 `#[cfg(test)] mod skip_ask;` 宣告，或將檔案移至 `loop_/tests/skip_ask.rs`。
- SA-246｜實作缺陷｜skip_ask 放行路徑的 allow 比對使用 `glob_match`（錨定字串開頭、不做子字串比對），測試規則 `WebFetch(example.org *)` 實際不會命中 `https://example.org/page`；且測試中 stdin 非終端機，命中 ask 規則會被 `decide` 拒絕。因此 `web_fetch_skip_ask_allows_when_url_matches_allow_rule` 與 `web_fetch_skip_ask_allow_wins_over_ask_rule` 會於非互動環境下取得 Prompt/Deny 而非 Allow，skip_ask 提前放行未被真正驗證，未滿足 REQ-246／FR-246-02 驗收條件。測試需改用可命中規則（如 `WebFetch(*)`）或調整比對語義，並以命中 allow 的 URL 斷言放行。

`webFetchAllowRulesSkipAsk` 欄位（預設 false、`#[serde(default)]`）、managed 層覆寫、`main_tool_arg` 新增 webfetch→url，以及 loop_.rs／settings.rs 空白行刪除與 module_lint 基準對齊，與任務相關且無誤；自動檢查亦未發現巢狀目錄、備份／暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 異動或憑證。
