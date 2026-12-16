**Task ID:** PR-224-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-082 的 PR #224（swe 分支 `SA-082-swe-20261519`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f386871dd9bc25f159851679a043d1e11dfa8e32
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-082 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/PR.diff | 21／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-224/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f386871dd9bc25f159851679a043d1e11dfa8e32`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-224-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f386871dd9bc25f159851679a043d1e11dfa8e32
**Review：** PASS

SA-082：`session attach/logs/stop/kill/rm` 與 `respawn` 的「找不到 session」分支在 `eprintln!("Session not found: {id}")` 後補 `std::process::exit(1)`；`tests/session.rs` 三個缺失-session 測試改為斷言 `.failure()`，錯誤訊息斷言保留。符合 REQ-062 FR-062-07 與 AC-062-06（輸出明確錯誤訊息並以非零退出碼結束）。未刪除既有行為、無與任務無關的改動、未改 scripts/hooks/.claude/.github/AGENTS.md、無備份暫存檔、無巢狀重複目錄、所有 .rs 位於 crates/、無憑證；docs/notes/swe/SA-082.md 新增 Redo 節屬任務相關文件。合併單自報 `cargo check --workspace --tests` 通過、`cargo test --workspace --no-fail-fast` 僅預先存在且無關的 `commands::import::tests::build_plan_codex_extracts_model_from_toml` 失敗；建置／測試／lint 與 merge-guard 最終由平台腳本判定，合併由 platform 以 merge commit 或使用者在 GitHub 執行。
