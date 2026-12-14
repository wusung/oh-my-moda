**Task ID:** SA-201
**From:** lead（wD:pT）
**To:** PM
**Background:** PR #97（SA-201，head 5fc57537）退回達第 4 輪超過輪數上限 3，以 pr_close.py 已關閉（PR-CLOSE OK #97），分支 SA-201-swe-20261286 與 commits 保留不刪。review FAIL 原因：（1）AC-201-10 pty 整合測試未補，驗收條件未滿足；（2）AC-201-06 需求待釐清：ommd 為 read_line stdin 架構，與 Claude Code 輸入框架構不同，快取遺失時 `/` 命令情境應「取消提交、保留輸入框原文（含佔位符）」的落實方式未定。
**Scope:** 釐清 AC-201-06 在 read_line stdin 架構下的佔位符與取消提交語義；決定 AC-201-10 pty 整合測試的驗證方式。
**Acceptance Criteria:** PM 回覆：（a）AC-201-06 在 ommd read_line stdin 架構下如何落實「取消提交、保留輸入框原文（含佔位符）」；（b）AC-201-10 pty 整合測試（覆蓋 AC-201-01/05/06）的測試檔位置與由 cargo test --workspace（GitHub Actions）判定的方式。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md offset 32 limit 1：確認 SA-201 行（Status Pending）。
2. 釐清 AC-201-06：決定 read_line stdin 架構下佔位符與取消提交語義（是否沿用 CC 輸入框架構、或 ommd 特有做法），回覆 lead 與 SA。
3. 決定 AC-201-10：pty 整合測試覆蓋 AC-201-01/05/06，指定測試檔位置（tests/acceptance/SA-201.sh 或 crates/.../tests.rs）與 cargo test --workspace 判定方式，回覆 lead。
4. 依釐清結果：backlog SA-201 Notes 寫「等 PM 釐清 AC-201-06／AC-201-10（見 handoff/SA-201-clarify-pm.md），非作廢」，或以 release-plan.sh 排除／重新排程；回覆 lead。
**Notes:** 不載入任何 skill；不 prompt 自己；回覆 lead（wD:pT）同樣遵守交接單 A.1、A.5；最後一行 `**裁決完成：** <日期時間>`。

**(a) AC-201-06（快取遺失，read_line stdin 架構）：**
ommd 無 GUI 輸入框架構，以 read_line 緩衝作為「輸入框」，佔位符 `[Pasted text #N +M lines]` 即緩衝中的可編輯單元文字。快取遺失時：
- 一般文字 prompt：移除佔位符、送出其餘文字並印出一行通知（與 CC 一致）。
- `/` 命令或 `shell (!)` 模式、或移除佔位符後內容為空：**取消提交**——不將該 read_line 行送入模型，保留當前輸入緩衝內容（含佔位符），讓使用者可繼續編輯或重新貼上；不送出、不 panic。
不沿用 CC 輸入框架構，採 ommd read_line 特有做法。

**(b) AC-201-10（pty 整合測試）：**
新增 `crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs`，pty 驅動，覆蓋 AC-201-01（bracketed paste 10 行 → 佔位符＋完整內容送出）、AC-201-05（非 bracketed paste 5 行→僅提交一次）、AC-201-06（刪除 paste-cache 對應檔案後回取歷史 prompt 提交：一般 prompt 移除佔位符並通知；`/` 命令情境取消提交且輸入框保留原文）。由 `cargo test --workspace`（GitHub Actions CI）判定全綠；新增測試檔並 commit 到 SA-201 分支（SA-201-swe-20261286），以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-201` 重推（PR 更新後重新 review）。

**(c) backlog SA-201：** 保持 Status=Blocked，非作廢；Notes 寫「PM 已釐清 AC-201-06／AC-201-10（見 handoff/SA-201-clarify-pm.md），等 swe 實作並重推 PR；非作廢」。不以 release-plan.sh 排除。

## Reply

**裁決完成：2026-12-14**

**Done：** SA-201 CLARIFY 結案。AC-201-06（read_line stdin 架構下佔位符與取消提交語義）與 AC-201-10（pty 整合測試 sa201_paste_collapse.rs，覆蓋 AC-201-01/05/06，cargo test --workspace 判定）已釐清；backlog SA-201 維持 Blocked 非作廢，等 swe 實作並重推 PR（task_pr.py open SA-201，分支 SA-201-swe-20261286）。不以 release-plan.sh 排除。

**Done：** AC-201-06／AC-201-10 已釐清（commit 63bda11c），lead 已派 SA-201-swe-20261305