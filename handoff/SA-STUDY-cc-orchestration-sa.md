**Task ID:** SA-STUDY-cc-orchestration（研究：Claude Code 是否有「以 session 為單位的 watchdog」來協調／調度所有 agent、推動卡住的 agent）
**From:** coordinator（使用者 2026-12-07 原話：「派 sa 去 study claude code 是否有類似 watchdog by session，負責協調/調度 所有 agents 的工作。包含推動卡住的 agents」）
**To:** sa（wD:p18）
**Background:** 我們現在用自製的 watchdog（scripts/coordinator-watch.sh＋event-watch.sh＋pump.sh＋patrol.sh，herdr 事件＋600 秒備援）推動各 tab 的 agent、處理卡住（AGENTS.md §7、.claude/skills/oh-my-moda-workflow/reference/automation.md）。使用者想知道 Claude Code 本身是否已有對應機制，可對標或取代。
**Scope:** 只研究與撰寫文件，不改程式碼與腳本。
**Acceptance Criteria:**
1. 列出 Claude Code 中與「多 agent 協調、調度、監看、喚醒卡住 agent」相關的功能，每項附官方來源（URL 或 docs 段落）與「實際行為」描述；查不到官方依據的標「未證實」。至少涵蓋：subagents／背景 agent、agent teams（teammates）、SendMessage／ListAgents（對照既有 REQ-148）、hooks（Stop、SubagentStop、Notification、TeammateIdle 或同類事件）、/loop 與 ScheduleWakeup、排程任務（schedule／cron）、Monitor 工具、Workflow（多 agent 編排）、remote control／跨 session。
2. 對照表：我們的 watchdog 每個職責（事件觸發、推進器規則、卡住偵測與中斷、資源上限、交接單路由）↔ Claude Code 對應功能（有／部分／無）。
3. 結論：Claude Code 有沒有「watchdog by session」；若有，ommd 缺口寫成 REQ（REQ-NNN，含 FR、可測驗收條件、來源）交 PM；若沒有，說明最接近的組合。
4. 產出：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-orchestration.md（＋必要的 REQ 檔），commit 只提交自己的檔案。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/automation.md 與 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（了解現況與既有 REQ，避免重複，特別是 REQ-148）。
2. 以 WebSearch／WebFetch 查 Claude Code 官方文件（code.claude.com／docs.anthropic.com），逐項記下來源 URL；不可憑記憶。
3. Write 研究檔（路徑見驗收 4），依驗收 1～3 的結構。
4. 有缺口才寫 REQ；Bash：git -C /home/ubuntu/Workspace/oh-my-moda add <檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-STUDY-cc-orchestration: …" -- <檔>，貼 git log -1 輸出。
5. 在本單 ## Reply 寫結論摘要（5 行內）與 commit hash；herdr agent prompt wD:pW 通知 PM（有 REQ 時），結果另以一行回覆 lead（wD:pT）。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）。所有指令用 Bash tool 實際執行並貼真實輸出。不讀憑證檔。

## Reply

**結論摘要**
完成 Claude Code 多 Agent 協調與調度機制研究，結論為 Claude Code 沒有完全對應的「watchdog by session」機制，但提供了可組合來實現類似功能的組件（事件系統、hooks 系統、/loop 迭代命令、cron 排程、subagent 管理、停止機制）。

**REQ 清單**
無需新增 REQ（現有 ommd watchdog 系統已提供足夠功能）

**Commit hash**
c3d80305

**PM 裁決：** 採納 SA 結論，現有 watchdog 系統足夠，無需新增 REQ。
**登錄 backlog：** 無新增項目。
**排定時程：** 不適用。
**完成：** 2026-12-10

**Done：** SA-STUDY-cc-orchestration-sa 完成，無需新增 REQ，現有 watchdog 系統足夠。
