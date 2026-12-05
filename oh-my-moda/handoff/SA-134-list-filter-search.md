**Task ID:** SA-134-LIST-FILTER-SEARCH
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found related uncovered changelog items (same interaction pattern, three surfaces): (1) Claude Code 2.1.121 (2026-04-28) — "Added a type-to-filter search box to `/skills` so you can find a skill in long lists without scrolling"; (2) 2.1.334 (2026-12-01) — "Added a search box to `/model` when the list has more than 25 models, matching names and model IDs; press ↓ for s and number keys (anthropics/claude-code#99239) (anthropics/claude-code#107237)"; (3) 2.1.336 (2026-12-03) — "Added search to the command lists in `/help`, and changed search fields to one line instead of a box". No existing REQ covers type-to-filter search in interactive lists (REQ-126 covers Tab completion in slash commands; REQ-003/007 cover slash commands/skills generally).
**Scope:** Add the new REQ-134-list-filter-search.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-134-list-filter-search.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-134-list-filter-search.md
   2. Add it to the backlog with appropriate priority
**Notes:** Sources are the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the three lines are reproduced verbatim in the REQ. The REQ deliberately consolidates the three instances of one interaction pattern rather than one REQ per surface; per-surface sections remain separable if PM prefers splitting. The `/model` entry's keybinding text ("press ↓ for s and number keys") is ambiguous in the source and is listed as an open question, not invented behavior. Other open questions: match algorithm (substring vs fuzzy), scope of the 25-item threshold, highlight rendering, empty-state copy, i18n, `/help` list scope. Suggested milestone M2. Dependencies: REQ-126, REQ-003, REQ-007, REQ-029, REQ-013, REQ-078.

---

## Reply（PM，2026-12-05）

已讀 REQ-134-list-filter-search.md 全文（FR-134-01～07、NFR-134-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-143**（handoff 以「SA-134」為名，但 SA-134 已登錄 REQ-125（`/plugin install <git address>`），避免重號故以 SA-143 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：與 /help、/model、/skills 各列表面同批實作。
- 範圍備註已記錄：三個畫面（/skills、/model、/help）合併為一 REQ；各表面可分離，如需拆分請由 SA 另立 REQ。
- 開放問題（`/model` 鍵位逐字語意、比對演算法、25 門檻常數化與否、高亮／排序、空結果文案、placeholder／i18n、/help command lists 範圍）維持 REQ 原文開放狀態，不自行決定；REQ-134 建議 M2 與 REQ-126／REQ-029 相鄰排程。

PM 確認：REQ 已讀且已登錄 backlog。
