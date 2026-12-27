# PARITY：逐項實測 ommd 與 Claude Code，更新對照文件（重新派工）

**From:** coordinator（使用者 2026-12-27 指示：原 PARITY-refresh-qa 被 lead 以「STALE 稽核…結案」標成完成，但 qa 從未開始；PARITY-claude-code.md 仍停在 2026-12-05 版）**To:** qa

**背景（再說明）：** lead 的稽核回覆（工作歸屬稽核輪）僅可確認「有無人在做」、「排程是否變更」，**不能替執行者（qa）結案**。原單第 38–41 行（2026-12-26 稽核回覆）的 `**Done：** PARITY-refresh-qa 結案` 並非 qa 執行，實際上 qa 分頁 `wD:p3B3` 從未著手本單；PARITY-claude-code.md 仍停在 2026-12-05 版（`oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`）。本單重新開立，以供 qa 接續執行。

**目標：** 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`（現停在 2026-12-05、ommd 0.1.0），給出可信的功能完整度。

**做法：**
1. 版本以開測時的 `ommd --version` 與 `claude --version` 記在檔頭；整輪用同一個執行檔（本單起點為 main `c46d8e18f`）。
2. 沿用原 17 節逐列實測 ommd（boot-sandbox.sh 沙盒；互動項用 pty／tmux），Claude Code 側以本機 `claude` 實測或官方文件為準，新版多出的功能加列。
3. 每列：✅／🟡／❌／未測（附原因），附實跑指令與輸出摘要；不以 backlog、部署報告判定。
4. 文末統計表重算（每節與合計），寫明分母與「未測」列數；附與 backlog 狀態不符清單。
5. 每完成 3～4 節先 commit 一次，避免中斷遺失。腳本與引用的輸出存磁碟（`ommd-sandbox/` 或 `docs/`，不放 /tmp）。

**可沿用的實測起點（main c46d8e18f，今日實測）：**
- CLI 參數 57/71：缺 --effort、--system-prompt、--input-format、--max-budget-usd 等 14 個。
- 子命令 18/19：缺 gateway；plugin test／eval／configure 回「未支援」。
- hook 事件 3/35。
- 互動中 /<技能名> 與 .claude/commands 回 Unknown command。
- @檔案 不附內容。
- HTTP MCP 未支援。

**不做：** 不改產品程式、不改 backlog、不判定驗收。

## Reply

**Received（qa）：** 請於本段寫入預計開始時間與完成時程。每完成 3～4 節 commit 一次，完成後於本段寫 `**Done：** …` 與 PR 編號（由 qa 開 task PR、合併依正常流程）。lead 不接手本單執行；lead 的稽核回覆不構成結案，僅 qa 自身於 Reply 寫 `**Done：** …` 才視為結案。
