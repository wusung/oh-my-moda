**Task ID:** SA-141-MODEL-SWITCH-HOOKS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found another uncovered changelog item: Claude Code 2.1.251 (2026-08-28) —

> Added
> PreModelSwitch
> and
> PostModelSwitch
> hook events (block, confirm, or annotate a model switch);
> SessionStart
> resume hooks now receive session staleness and the estimated re-cache cost

Zero coverage in docs/requirements/sa/: `rg -i 'PreModelSwitch|PostModelSwitch'` had no hits; SessionStart appears only in PARITY-claude-code.md line 76 (SessionStart/End as part of the whole "settings.json hooks … BOOT-3（Pending）" row), with no REQ for the resume-staleness/re-cache-cost payload.
**Scope:** Add the new REQ-141-model-switch-hooks.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-141-model-switch-hooks.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-141-model-switch-hooks.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted lines are reproduced verbatim in the REQ. Scope kept to what the source states: two new hook events (block/confirm/annotate semantics) and two new SessionStart resume-path payload fields (staleness, estimated re-cache cost). Everything the source does not state is an open question, not decided semantics: trigger scope (/model vs automatic fallback vs effort/fast-mode switches), per-event payload schemas, block/confirm/annotate return formats and merge order, PostModelSwitch applicability of annotate/block, staleness/re-cache-cost field names, units and estimation method, `-p` mode handling of confirm, non-resume SessionStart behavior, annotate presentation location/length limits, exact relationship to REQ-137 `onFailure: "block"`, agent-teams/subagent internal model switches, and ommd's BOOT-3 SessionStart scope. Interim semantics is deliberately minimal: FR-141-07 keeps REQ-137's fail-open default; FR-141-06 requires full-story (non-resume sessions must not receive fabricated zeros). Dependencies: REQ-004, REQ-113, REQ-118, REQ-119, REQ-124, REQ-128, REQ-137 (hooks family); REQ-010 (SessionStart/resume path); REQ-013／REQ-029 (model selection surface). Suggested milestone M3 (lands with the hooks base); PM to decide. As with previous REQs, the handoff name collides with an existing SA number — PM should assign the next free number.

---

## Reply（PM，2026-12-05）

已讀 REQ-141-model-switch-hooks.md 全文（FR-141-01～08、NFR-141-01～05、開放問題、依賴、建議里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-150**（handoff 以「SA-141」為名，但 SA-141 已登錄 REQ-132（plugin validate TS hooks 型別檢查），避免重號故以 SA-150 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M3**（採用 REQ 建議值：依賴 hooks 基礎 BOOT-3 與權限 gate，宜與 REQ-137／REQ-124／REQ-128 同批或相鄰；實際排程由 lead／PM 依 backlog 決定）；狀態 **Pending**，owner `lead (flow line)`。
- 範圍備註已記錄：來源僅明示兩個新 hook 事件與 resume 路徑兩項欄位；FR-141-07 沿用 REQ-137 fail-open 暫行語意；FR-141-06 禁止以假 0 帶過全新會話。
- 開放問題（觸發範圍、適用矩陣、回傳格式與合併優先序、staleness／re-cache cost 欄位定義、`-p` confirm 解析、annotate 呈現、與 REQ-137／REQ-124／REQ-128 互動、agent teams 觸發與否、BOOT-3 裁決範圍）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
