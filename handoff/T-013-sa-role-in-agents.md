**Task ID:** T-013
**From:** lead (wD:pT)
**To:** qa
**Assignee:** qa-1 (wD:p0)（T-010 commit 後才可開始）
**Background:** 使用者新增常駐角色 sa（System Analyst），tab `wD:t12`、pane `wD:p18`：持續分析 Claude Code 功能、撰寫需求，交給 pm 更新 proposal／backlog。
**Scope:** 只修改 /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，精確局部 Edit，嚴禁刪除段落或佔位文字。開工前先 `cp AGENTS.md handoff/backup/T-013/AGENTS.md.bak`（先 mkdir -p）。
**Required edits:**
- Overview 表：新增 sa 列（Purpose：系統分析，持續分析 Claude Code 功能並撰寫需求；pane `wD:p18`；`moda`）。
- Multi-Instance Roles 規則 1：單一實例清單加入 sa（pm、platform、sa、coordinator）。
- §1 Responsibilities 表：新增 SA 列。Do：分析 Claude Code 功能與 oh-my-moda 差距、撰寫 REQ（功能描述、FR、NFR、可測試驗收條件、來源）。Do Not：寫 code、決定優先順序（PM）、做架構決策（Lead）。Inputs：Lead 指派批次、PM 澄清需求。Outputs：docs/requirements/sa/README.md 與 REQ-NNN-*.md。DoD：PM 接收並排入 backlog。
- §2 Handoff Matrix：新增 `Lead → SA`（指派分析批次）、`SA → PM`（需求批次完成 → PM 更新 proposal/backlog → 回覆 Lead）。
- §3 Standard Workflow：第 1 步前加入「0. SA 分析 Claude Code 功能寫成 REQ → PM」。
- §4 Artifact Storage：加入 `SA requirements: docs/requirements/sa/`。
- §6 Pane ID：加入 `SA: wD:p18 (tab wD:t12)`。§7 責任分工：卡關單一實例清單加入 SA。
- 工作線：sa 屬 lead（流程線）。
**Acceptance Criteria:** `rg -n '\bsa\b|SA' AGENTS.md` 涵蓋上述 8 處；Shared Agent Skill、Notes、Example Session 完整保留；行數大於修改前；`git commit -m "docs(agents): T-013 add sa role"`（不得用 -c user.name/-c user.email）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
**Reply:** 修改行號範圍、wc -l、commit hash。
