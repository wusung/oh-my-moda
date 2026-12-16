**Task ID:** PR-224-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-082 的 PR #224（swe 分支 `SA-082-swe-20261519`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 70c2a2ffdaff14ee2a271cbe75bbb765085d1057
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-082 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/PR.diff | 69／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `70c2a2ffdaff14ee2a271cbe75bbb765085d1057`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-224-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 70c2a2ffdaff14ee2a271cbe75bbb765085d1057
**Review：** PASS

本 PR #224（SA-082-swe-20261519）包含兩筆 commit，皆為 SA-082 所需：
1. `70c2a2ff`：將 `ForwardSubagentArgs`、`AgentPromptArgs` 從 `src/args.rs` 移回 `commands/args/forward_subagent.rs` 與 `commands/args/agent_prompt.rs`，重建 `commands/args/mod.rs`、`commands/mod.rs` 模組宣告，恢復 `commands/agent_prompt.rs` 的 `use` 引用。純搬移，不改行為；args.rs 回復 773 行 ≤ FILE_MAX 800，消除 CI lint 違規（`module_lint` MODULE-LINT OK）。
2. `f386871d`：`session attach/kill/logs/rm/stop` 與 `respawn` 在「找不到 session」分支 `eprintln` 後呼叫 `std::process::exit(1)`，使退出碼為非零，符合 REQ-062 FR-062-07 / AC-062-06。既有三個缺失-session 測試改為斷言 `.failure()`，錯誤訊息斷言保留。

核對結果：
- 驗收條件：AC-062-06 已滿足（不存在 id 回傳非零退出碼並輸出 `Session not found: <id>`）；AC-062-01～05 依 PM 判定（2026-12-16 21:30）不實作，非本 PR 缺陷。
- 正確性：無邏輯 bug、無 panic/unwrap 於使用者輸入、無錯誤被吞掉；`exit(1)` 置於「找不到」分支後，不影響既存成功路徑。
- 無刪除既有行為、無與任務無關的改動、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。
- 驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 63/64，唯一失敗為預先存在且與本任務無關的 `commands::import::tests::build_plan_codex_extracts_model_from_toml`（temp 路徑斷言），未動；`module_lint` 通過。
- 外部規格：REQ-062 NFR-062-03 所訂 `Error:` 前綴／引號格式屬既有行處，非本 PR 修法範圍（PM 已將 AC-062-01～05 排除），不列為本 PR 阻礙。

無需釐清，判定 PASS，可進 merge-guard／CI 併入 main。
