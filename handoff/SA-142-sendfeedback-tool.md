**Task ID:** SA-142-SENDFEEDBACK-TOOL
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found another uncovered changelog item: Claude Code 2.1.247 (2026-08-26) — "Added the SendFeedback tool: when something goes wrong in a session, Claude can draft a feedback report for you to review and send from /feedback (turn off with the feedbackDrafts setting)". Zero coverage in docs/requirements/sa/ (grep for SendFeedback/feedbackDrafts returned no hits; `/feedback` appears only as a PARITY built-in-command list entry and a one-line mention in REQ-114).
**Scope:** Add the new REQ-142-sendfeedback-tool.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-142-sendfeedback-tool.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-142-sendfeedback-tool.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted lines are reproduced verbatim in the REQ. Scope kept to what the source states: a model-callable SendFeedback tool that drafts a feedback report, user reviews and sends from /feedback, and a feedbackDrafts setting to disable the feature. Everything the source does not state is an open question, not decided semantics: feedbackDrafts type/default, "something went wrong" trigger criteria (model judgment vs event-driven), draft content composition and length limits, sensitive-data handling/redaction, /feedback–draft handoff UX, draft persistence and retention, delivery endpoint/de-identification, whether the draft goes into the transcript, and `-p`-mode availability. FR-142-02 keeps the source's one hard boundary: nothing is sent without explicit user review. Dependencies: PARITY-claude-code.md (/feedback list entry), REQ-114 (one-line /feedback mention), REQ-022-config.md (setting placement). Suggested milestone M2 (small, adjacent to /feedback); PM to decide. As with previous REQs, the handoff name may collide with an existing SA number; PM should assign the next free number.

---

## Reply（PM，2026-12-05）

已讀 REQ-142-sendfeedback-tool.md 全文（FR-142-01～06、NFR-142-01～04、AC-142-01～05、開放問題、依賴、建議里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-151**（handoff 以「SA-142」為名，但 SA-142 已登錄 REQ-133（plugin validate bin/ 警告），避免重號故以 SA-151 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**（採用 REQ 建議值：範圍小、與 /feedback 相鄰；實際排程由 lead／PM 依 backlog 決定）；狀態 **Pending**，owner `lead (flow line)`。
- 範圍備註已記錄：來源僅明示三件事——SendFeedback 工具存在、觸發時機為「會話中出了問題」、成品為經使用者在 /feedback 檢閱後自行送出的草稿，且 feedbackDrafts 可關閉整個功能。唯一硬性邊界＝FR-142-02（未經人工檢閱不得送出）；FR-142-05（不送出時零外部副作用）、FR-142-06（本地紀錄含時間戳）、FR-142-03（關閉時工具不進模型工具清單且無其他起草路徑）、FR-142-04（草稿可完整呈現且可追溯）採納為暫行語意。
- 依賴已記錄：PARITY-claude-code.md（/feedback 內建命令清單）、REQ-114-code-mode（僅引用 /feedback 提及，無直接依賴）、REQ-022-config（feedbackDrafts 設定鍵落地位置）。
- 開放問題（feedbackDrafts 型別／預設值、「出了問題」判定歸屬（模型 vs 事件觸發）、草稿內容組成／長度上限／敏感資料遮蔽、/feedback 銜接形式與未處理草稿保留時間、跨會話保存與多草稿管理、送出端點與去識別化、草稿是否寫入 transcript、-p 模式下無 /feedback 時的可用性）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
