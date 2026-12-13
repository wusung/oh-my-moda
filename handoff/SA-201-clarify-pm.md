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
