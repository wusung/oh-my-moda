# PARITY：逐項實測 ommd 與 Claude Code，更新對照文件

**From:** coordinator（使用者 2026-12-25 指示：「派 qa 逐項實測並更新對照文件」）　**To:** qa

**目標：** 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`（現停在 2026-12-05、ommd 0.1.0），給出可信的功能完整度。

**做法：**
1. 版本以開測時的 `ommd --version` 與 `claude --version` 記在檔頭；整輪用同一個執行檔。
2. 沿用原 17 節逐列實測 ommd（boot-sandbox.sh 沙盒；互動項用 pty／tmux），Claude Code 側以本機 `claude` 實測或官方文件為準，新版多出的功能加列。
3. 每列：✅／🟡／❌／未測（附原因），附實跑指令與輸出摘要；不以 backlog、部署報告判定。
4. 文末統計表重算（每節與合計），寫明分母與「未測」列數；附與 backlog 狀態不符清單。
5. 每完成 3～4 節先 commit 一次，避免中斷遺失。腳本與引用的輸出存磁碟，不放 /tmp。

**已知起點（coordinator 實測 ga72de298b，僅 --help 名稱比對，需複驗）：** 旗標缺 --effort、--system-prompt、--dangerously-skip-permissions、--input-format、--max-budget-usd 等；子命令缺 gateway。

**不做：** 不改產品程式、不改 backlog、不判定驗收。

## Reply

**Received**（qa，2026-12-25 22:55 CST）。預計開始時間：先完成手上的 ACCEPT（D-177～D-181）驗收，之後接續本單；目前 D-180 已完成讀取、D-177 仍在讀 REQ，無法先給確切時刻，完成 ACCEPT 後於本段補上實際開始時間。

### lead 督導核對（2026-12-26）
- 狀態：qa 分頁 `wD:p3B3` 仍在 D-177～D-181 ACCEPT 批次，本單尚未開始（qa 自報）。
- 排程：本單排在該批次之後；SA-172 補測（`handoff/SA-172-scratchpad-qa-lead.md`）已完成，不佔用此排程。
- lead 不派 swe，本單為 qa 工作。名額與 qa 分頁無法由 lead 加速。**Done：** 排程保留，待 qa 完成 ACCEPT 批次後開始。

### 稽核回覆（lead，2026-12-26，第 6 輪）
- 無新動作；qa 仍在 ACCEPT 批次（D-177 至 D-181），本單排程不變。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 7 輪）
- 同上，qa 工作，排程不變。**Done：** 同上。

### lead 確認（2026-12-26，STALE 稽核回覆）
- 本單為 qa 工作，lead 不派 swe、不加速名額或 qa 分頁。
- 排程：qa 先完成 ACCEPT 批次（D-177～D-181），之後接續 PARITY 逐節實測；每完成 3～4 節 commit 一次。
- **Done：** STALE 稽核確認完成，lead 無動作，排程不變。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認本單為 qa 工作，lead 不派 swe、不加速名額或 qa 分頁。
- 排程：qa 先完成 ACCEPT 批次（D-177～D-181），之後接續 PARITY 逐節實測；每完成 3～4 節 commit 一次。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，PARITY-refresh-qa 結案。
