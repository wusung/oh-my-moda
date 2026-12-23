**Task ID:** 待確認：`ommd plugin uninstall` 後外掛目錄仍在（SA-063 #5a）
**From:** coordinator
**To:** pm
**Background:** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c840e208b-classification.md 列為唯一沒有單的產品缺陷，屬推測（建議 Low）。
**Scope:** 對照 Claude Code 行為，確認 SA-063／SA-083 重做範圍是否已含；不含且確屬差異才開缺陷單。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply
**PM（2026-12-23）：不另開缺陷——已在 SA-063 重做範圍內。**
- 對照 REQ-063：FR-063-05「`ommd plugin uninstall <plugin>`（別名 `remove`）必須**完整移除外掛及其註冊資訊**」已涵蓋「目錄不得殘留」；NFR-063-02 要求 uninstall 不遺留半完成狀態。Claude Code 的 `plugin uninstall` 也移除外掛安裝內容（對標一致），故 #5a（`~/.claude/skills/<name>/` 殘留）屬現行實作缺陷，由 SA-063（Redo，狀態 Redo）修正，不另立缺陷單。
- **驗收缺口（請 sa 於 SA-063 重做時補）：** 現行 AC-063-05 只驗「`plugin list` 不再列出、skills 不再載入」，未明驗安裝目錄已移除。請在 AC-063-05（或新增一條 AC）加上：uninstall 完成後，該外掛的安裝目錄（`~/.claude/skills/<name>/` 或對應 plugin 安裝路徑）不存在；`--purge` 的差異（若有）一併寫明。這樣 SA-063 重做才會確實修掉 #5a。
- SA-083 無須另動：其剩餘範圍（rc.18 PM 列 #2b、#2c、#4b）不含目錄殘留，#5a 歸 SA-063。

**Done：** 2026-12-23 PM —— #5a 確認屬 SA-063 重做範圍（FR-063-05 完整移除），不另開缺陷；已請 sa 於 SA-063 重做補 AC-063-05 的目錄移除驗證（backlog SA-063 已註記）。本單無後續。
