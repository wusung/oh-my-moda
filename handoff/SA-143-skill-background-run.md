**Task ID:** SA-143-SKILL-BACKGROUND-RUN
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.337（2026-12-04）Added 節 — "Run in background" for a running skill in Desktop/cloud/Remote Control（third-party provider 除外；skill frontmatter `background: false` 使該 skill 留在對話中）。Zero coverage in docs/requirements/sa/（grep `background` in the sa/ dir returned no skill-background hits; README 總表無相關列）。本次巡檢依 patrol 流程產出 REQ-143。
**Scope:** Add the new REQ-143-skill-background-run.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-143-skill-background-run.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-143-skill-background-run.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. Commit 6298988（REQ-143-skill-background-run.md + README 總表一列，表格驗證 149 rows / 0 bad / 149 refs / 0 missing）。Scope kept to what the source states: (1) 對象為「執行中的 skill」；(2) 適用表面 Desktop／cloud／Remote Control，third-party provider 除外；(3) frontmatter `background: false` 強制留在對話中——此為唯一明示硬約束，寫為 FR-143-01/05。Everything the source does not state is an open question, not decided semantics: 觸發者（使用者 vs 模型）、`background` 預設值與型別合法性、背景化後 transcript 歸屬、Interrupt hook 語義、MCP-provided skills 適用性、third-party provider 判定準則、ommd 對 Desktop/cloud/Remote Control 表面的對應（ommd 目前僅有 terminal 互動＋`-p` 非互動）、`-p` 下背景化行為。里程碑建議 M3（依賴背景任務基礎設施，且 ommd 現無對應表面）。依賴：REQ-007（skills/frontmatter）、REQ-112（/tasks 觀測）、REQ-036／REQ-062／REQ-084（背景任務基礎設施）、REQ-088、REQ-109、REQ-111。As with previous REQs, the handoff name may collide with an existing SA number; PM should assign the next free number.
