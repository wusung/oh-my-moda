**Task ID:** PR-114-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-214 的 PR #114（swe 分支 `SA-214-swe-20261310`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1d1a0c8e52c9690b6eb2bdbf4c2dd29ae63a480a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-114/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-214 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-114/PR.diff | 633／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-114/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-114/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1d1a0c8e52c9690b6eb2bdbf4c2dd29ae63a480a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-114-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1d1a0c8e52c9690b6eb2bdbf4c2dd29ae63a480a
**Review：** FAIL
- SA-214｜實作缺陷｜`crates/oh-my-moda-agent/src/loop_.rs`：`permission_gate` 新增 `matches!(rule, RuleDecision::Deny(_))`，但 `RuleDecision` 未實作 `Copy`（derives 僅 Debug/Clone/PartialEq/Eq），`matches!` 會 move `rule`，緊接著 `decide(..., &rule, ...)` 借用已移動的值 → rustc E0382，`cargo build`/`cargo test` 無法編譯；應改為 `matches!(&rule, RuleDecision::Deny(_))`。
- SA-214｜實作缺陷｜`crates/oh-my-moda-agent/src/scratchpad/tests.rs`：`scratchpad_slug_replaces_non_alphanumeric` 輸入 `/tmp/my project-1.0`，依規格「所有非 [A-Za-z0-9] → `-`」正確輸出為 `-tmp-my-project-1-0`，斷言期待 `-tmp-my-project--1-0` 多了一個 `-`，`cargo test` 會於此斷言失敗。

摘要：其餘改動（session 啟動即建立 scratchpad、omod-<uid> 層 0700、slug 路徑、symlink/屬主防護、FR-197-08 降級不 panic、非 bare 注入說明段、bare 僅省略說明段而機制照常、hooks PreToolUse／Stop 帶 scratchpad_dir、Bash 子行程 OMMD_SCRATCHPAD_DIR、--help 說明與 Windows 路徑實作報告）整體可對照 REQ-197 FR-197-01..10 與 AC-197-01..11；上述兩項為編譯／測試層級缺陷，必須在原分支修正後重推，否則合入 main 會中斷 CI build/test。
