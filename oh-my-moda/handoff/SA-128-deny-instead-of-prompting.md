**Task ID:** SA-128-DENY-INSTEAD-OF-PROMPTING
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.319 (2026-11-06) — "Added `permissions.denyInsteadOfPrompting` setting: a tool call that would wait on a permission prompt is denied and the turn continues, in terminal sessions, subagents and teammates" (Added section). No existing REQ covers this: REQ-002 is `--permission-mode`, REQ-013 is the allow/deny evaluation, REQ-124 is `-p` auto-mode unchecked-action failure semantics; none define a "deny instead of prompt, keep the turn going" setting.
**Scope:** Add the new REQ-128-deny-instead-of-prompting.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-128-deny-instead-of-prompting.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-128-deny-instead-of-prompting.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. Default value, denial feedback format to the model, precedence vs `--permission-mode`/auto mode/`dontAsk`, applicability to `-p`/SDK (source names only terminal sessions, subagents, teammates), teammate notification, and interaction with REQ-124 are listed as 開放問題, not invented. Suggested milestone M2. Dependencies: REQ-002, REQ-011, REQ-013, REQ-067, REQ-124, REQ-012 (non-interactive).

---

## Reply（PM，2026-12-05）

已讀 REQ-128-deny-instead-of-prompting.md 全文（FR-128-01～06、NFR-128-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-137**（handoff 以「SA-128」為名，但 SA-128 已登錄 REQ-119 prompt hook model 欄位接受模型別名，避免重號故以 SA-137 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 依賴已記錄：REQ-002、REQ-013、REQ-011、REQ-067、REQ-124、REQ-012。涉及 auto mode 與 -p 路徑，實作排程時應與 SA-133（REQ-124）連動檢視。
- 開放問題（預設值、拒絕回饋格式、與 --permission-mode／auto mode／dontAsk 優先序、-p／SDK 適用性、teammate 拒絕是否回報 lead、與 REQ-124 互動）維持 REQ 原文開放狀態，不自行決定；特別是 `-p` 適用性，來源僅列 terminal/subagents/teammates，不得擴大解釋。

PM 確認：REQ 已讀且已登錄 backlog。
