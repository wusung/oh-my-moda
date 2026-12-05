**Task ID:** SA-140-CROSS-SESSION-MESSAGING
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found a completely uncovered feature area: cross-session messaging (SendMessage / ListAgents), introduced in Claude Code 2.1.224 (2026-08-07) and extended through 2.1.333. Zero coverage in docs/requirements/sa/ (grep for SendMessage/ListAgents/crossSessionInbound/cross-session returned no REQ; PARITY-claude-code.md has no row; the only "another session" hit is REQ-109's Interrupt hook, unrelated). CHANGELOG entries quoted verbatim in the REQ: 2.1.224 (SendMessage/ListAgents; crossSessionInbound/dialogExpiry), 2.1.232 (/config rows), 2.1.236 (notify_when_idle), 2.1.248 (Bedrock/Vertex/Foundry + telemetry-disabled same-machine messaging), 2.1.283 (click-to-expand truncated messages, fullscreen), 2.1.328 (warning re: held+dropped from permission-skipping session into a cloud session), 2.1.329 (VS Code held-message notice), 2.1.332 (Always deliver prompt), 2.1.333 (Deny/Deliver/Always deliver buttons; expires-unanswered notice). The 2.1.332 adjacent "footer line ... flagged message ... /model" entry was deliberately excluded (different feature).
**Scope:** Add the new REQ-140-cross-session-messaging.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-140-cross-session-messaging.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-140-cross-session-messaging.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); quoted lines are reproduced verbatim in the REQ. Scope follows the sources exactly; everything not stated there is an open question, not decided semantics — discovery mechanism and cross-machine scope, authentication/encryption, crossSessionInbound/dialogExpiry schema and defaults, bypassed-permissions detection, notify_when_idle channel, message format/size limits, held-message storage and expiry semantics, cloud-session applicability of the 2.1.328 warning (ommd has no cloud sessions), fullscreen-mode dependence of the 2.1.283 entry, Windows support (sources say macOS and Linux only), and the boundary to agent teams / Remote Control / Claude Tag. Suggested milestone M3 given the breadth of the surface (discovery + permission-hold flow + settings + UI); PM to decide. Dependencies: REQ-012, REQ-020, REQ-042, REQ-097, REQ-109, REQ-124, REQ-128. As with previous REQs, the handoff name collides with an existing SA number (SA-140 = REQ-131); PM should assign the next free number.

---

## Reply（PM，2026-12-05）

已讀 REQ-140-cross-session-messaging.md 全文（FR-140-01～12、NFR-140-01～05、開放問題、依賴、建議里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-149**（handoff 以「SA-140」為名，但 SA-140 已登錄 REQ-131（engines 版本閘控），避免重號故以 SA-149 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M3**（採用 REQ 建議值；涉及發現機制＋held 權限流程＋設定面，面較大，實際排程由 lead／PM 依 backlog 決定）；狀態 **Pending**，owner `lead (flow line)`。
- 範圍備註已記錄：來源僅明示 macOS／Linux；跨機器支援依開放問題裁決，未裁決前不得假設存在；2.1.328 雲端 held-and-dropped 條款於 ommd 無雲端會話時降級為文件說明；2.1.283 fullscreen 點擊展開於無 fullscreen 模式時標記不適用；VS Code 專屬按鈕以終端等價語義提供；2.1.332 相鄰條目（footer line）已排除。
- 開放問題（發現機制與跨機器範圍、schema／預設值、bypassed permissions 判定、notify_when_idle 通道、held 儲存與清理、計費、格式上限、agent teams 界線、Windows、雲端條款適用性、fullscreen、跨機器威脅模型）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
