**Task ID:** T-001
**From:** lead (wD:pT)
**To:** qa
**Assignee:** qa (wD:p0)
**Background:** 使用者決定 swe/test/qa 採多實例，並要求 lead 只做決策與指派。需把以下規則寫入流程文件。
**Scope:** 只修改 /home/ubuntu/Workspace/oh-my-moda/AGENTS.md。只用精確局部 Edit；嚴禁刪除既有段落或以佔位文字（例如 "[existing content unchanged]"）取代任何內容。
**Rules to document:**
1. swe、test、qa 為多實例角色：swe-1..swe-10、test-1..test-10、qa-1..qa-10，每角色上限 10。tab label 與 herdr agent name 相同。按任務需要建立，不預先開滿；達上限時排隊。lead、pm、platform、coordinator 為單一實例。
2. 一個實例只處理一個 Task ID。完工（交付物已落檔、接收方回覆 Accepted）後，由指派者直接關閉該 tab（`herdr tab close <tab_id>`），不保留閒置實例。
3. test-N 發現缺陷退回原 swe-N；原 swe-N 已關閉時，lead 重新指派新 swe-N，並附原 Task ID 與缺陷報告。qa-N 稽核退回同理。peer review 必須由另一個 swe-N 執行（不得自審）。
4. Lead 職責：只負責決策、拆解、指派、驗收；不直接產出交付物（code、文件、測試），所有產出經 `herdr agent prompt` 指派給對應角色。
5. 交接訊息以檔案形式放在 /home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-<slug>.md，派工時以 `herdr agent prompt <pane> "請執行 handoff/<file>.md"` 指向該檔。
**Required edits:**
- 新增小節 `### Multi-Instance Roles (swe / test / qa)`（放在 Role Handoff Interfaces 內），涵蓋規則 1–3 與建立指令範例：`herdr tab create --workspace wD --label swe-N --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda`，再 `herdr pane run <pane_id> moda`（pane_id 取自 JSON 回應）。
- Overview 表、Handoff Matrix、Pane ID Verification：swe/test/qa 改為 swe-N/test-N/qa-N 表示法。
- Lead 職責列（Responsibilities 表）加入規則 4。
- Handoff Mechanism 加入規則 5；Artifact Storage 加入 `handoff/`。
**Acceptance Criteria:**
- 規則 1–5 皆可在 AGENTS.md 找到對應文字。
- `## Shared Agent Skill/Script in Repository`、`## Notes`、`## Example Session` 三節完整保留，無佔位文字。
- 檔案行數不少於修改前（209 行）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
**Reply:** 完成後回報修改的行號範圍與摘要。
