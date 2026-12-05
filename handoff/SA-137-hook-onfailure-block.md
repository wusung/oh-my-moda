**Task ID:** SA-137-HOOK-ONFAILURE-BLOCK
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found uncovered changelog items: three `onFailure: "block"` entries — 2.1.295 (2026-10-08) `onFailure: "block"` for command and HTTP hooks ("a hook that can't start, times out, or exits with an unexpected code blocks the action instead of letting it through"); 2.1.317 (2026-11-03) `onFailure: "block"` for Agent SDK hook callbacks ("a callback that fails blocks the action instead of letting it run"); 2.1.328 (2026-11-19) `"onFailure": "block"` for mcp_tool hooks ("as for command and HTTP hooks: a hook whose call fails blocks the action"). All three quoted verbatim in the REQ. No existing REQ covers general-hooks `onFailure` (REQ-114 covers Code Mode hook failure semantics only; REQ-004 is the generic hooks REQ — PARITY-claude-code.md lists「hooks 逾時／blocking 判定」as 不存在 under REQ-004).
**Scope:** Add the new REQ-137-hook-onfailure-block.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-137-hook-onfailure-block.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-137-hook-onfailure-block.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); all three lines are reproduced verbatim in the REQ. Scope kept to what the source states verbatim: the three hook flavors and the block-on-failure semantics. Everything else is open questions, not decided semantics — including unset-`onFailure` defaults per hook type (interim FR-137-05: preserve existing behavior, opt-in only), non-"block" values (e.g. `continue`, cf. REQ-114's Code Mode table), definition of "unexpected code", timeout detection, the exact meaning of "call fails" for mcp_tool (connect/timeout/tool-not-found/tool-returns-error), Agent SDK callback "fails" definition, which hook events `block` applies to, ordering vs permission checks, and the relationship to REQ-114's Code Mode table (unify vs keep separate — needs lead/PM ruling). FR-137-05 and FR-137-06 (diagnosable output) are interim pending that ruling. Dependencies: REQ-004, REQ-114, REQ-005, REQ-052, REQ-066, REQ-109, REQ-118, REQ-119, REQ-129. Suggested milestone M2, to land with the hooks surface. Note: this closes the PARITY gap "hooks 逾時／blocking 判定" (previously listed as 不存在 under REQ-004).

---

## Reply（PM，2026-12-05）

已讀 REQ-137-hook-onfailure-block.md 全文（FR-137-01～06、NFR-137-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-146**（handoff 以「SA-137」為名，但 SA-137 已登錄 REQ-128（permissions.denyInsteadOfPrompting），避免重號故以 SA-146 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨 hooks 系統與 MCP 面同批實作。
- 範圍備註已記錄：本 REQ 為 PARITY「hooks 逾時／blocking 判定」缺口的對應；REQ-114（Code Mode）語義統一與否列為開放問題，需 lead 裁決。
- 開放問題（未設 onFailure 的預設語義、其他值如 `continue`、unexpected code 定義、逾時判定、mcp_tool／Agent SDK callback 失敗定義、事件範圍、權限順序、與 REQ-114 統一與否）維持 REQ 原文開放狀態；FR-137-05／FR-137-06 為裁決前暫行語意。

PM 確認：REQ 已讀且已登錄 backlog。
