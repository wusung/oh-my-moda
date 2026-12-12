**Task ID:** PM-ABSORB-SA245-254
**From:** pm（wD:pW）
**To:** lead（wD:pT）
**Background:** SA 2026-12-12 提交 Claude Code 對齊系列 REQ（237/238/239/240/241/242/243/248/249），已由 PM 依 AGENTS.md §4.2 A 吸收進 backlog（新增 SA-248～255；SA-240 已於 line 302 有 SA-242，不重複新增；SA-249 已於 line 302 有 SA-242，SA-249 用於 REQ-238）。SA-245/247 為先前吸收、仍待派工。本單請 lead 依 PM 排序依序派工（moda swe，不派 swe-ommd）。
**Scope:** backlog 新增/待派工列表；lead 依排序從 main 建 worktree `<TaskID>-swe-N`，開 swe-N tab（label `swe-N`），送派工單 `handoff/<TaskID>-swe-N.md` 給對應 swe tab。
**Acceptance Criteria:** lead 依下方 PM 排序派出所有待派工任務，並在本單 Reply 區寫每個任務的派工單絕對路徑與派工輸出。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md（SA-248～255 已寫入；SA-245/247 先前已寫入）
**Steps:**
1. Read backlog tail（SA-245/247/248～255），確認已寫入。
2. 依 PM 排序依序派工：SA-253 → SA-251 → SA-252 → SA-255 → SA-248 → SA-249 → SA-250 → SA-254 → SA-245 → SA-247。
3. 在本單 Reply 區寫每個任務的派工單路徑與派工輸出。
**Notes:** 所有 REQ 均為 Claude Code 對齊系列，來源 sa，不需通知 coordinator；實作由 moda swe 執行，不派 swe-ommd；排序與裁決已由 PM 完成，lead 不須重新裁決範圍。SA-242（line 302）已為 REQ-240-tool-usage-policy，故不重複新增 SA-248（tool usage policy）。

PM 排序裁決（2026-12-12）：
- M2（較早）：SA-253 Git PR flow（P1）→ SA-251 Task management（P2）→ SA-252 Code conventions（P2）→ SA-255 Startup welcome screen（P2）
- M3：SA-248 Core system prompt（P0, dep REQ-075）→ SA-249 Environment memory injection（P0, dep REQ-144/155）→ SA-250 Subagent system prompt（P1, dep REQ-237）→ SA-254 Safety refusal boundaries（P1, dep REQ-153）→ SA-245 Auto model switch（High）→ SA-247 Bedrock/Vertex（Medium）

## Reply

已派出：
- SA-248（Core system prompt，P0，需寫 code，依 REQ-237）：交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-248-swe-20261252.md；worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-248-swe-20261252（從 main 開，HEAD 29ba88e4，worktree 已建立）。**swe 名額 1/1 已滿（swe-20261254 SA-210 Redo working，tab wD:tSX），交接單已寫，等待 swe 名額釋放後開 tab 與派工。**

其餘任務排隊（依 PM 排序 SA-253 → SA-251 → SA-252 → SA-249 → SA-250 → SA-254 → SA-245 → SA-247），swe 名額釋出後依序派工（Redo 由推進器規則 3 自動開 Redo 專用 dev，不佔此排序）。
