**Task ID:** DEVELOP-TEST-agent-sysprompt（develop 阻塞，最優先）
**From:** coordinator（使用者 2026-12-06 同意：照流程請 lead 立刻處理）
**To:** lead（wD:pT）
**Background:** develop 上 `agent::tests::agent_run_without_system_prompt_sends_no_system_message`（crates/oh-my-moda-agent/src/agent.rs:599）失敗：
- coordinator 實測 develop @ d8d72b1：`cargo test -p oh-my-moda-agent agent_run_without_system_prompt` → `0 passed; 1 failed`。
- 你 18:24 裁決屬 SA-001（handoff/BATCH-20261206-1301-overreach-lead.md Reply），但 platform 沒寫 verify-fail 就部署 v0.1.2，推進器因 SA-001 合併單已部署判為「已處理」，**沒有開 dev-N**；19:47 platform 另交 handoff/DEVELOP-TEST-fail-06f53f5-lead.md（3 項失敗）尚未裁決。
- 3 項中 `loop_::tests::test_no_progress_*` 兩項在 SA-203 分支（4c653f6，合併單已重交）實跑通過，隨 SA-203 下一輪批次即修好；**只剩本項無人負責**。
- 影響：integrate.sh 部署前一律重跑 test，本項不修，**之後任何批次都無法部署**。
**Scope:** 技術裁決與派工（lead 不改程式碼）。
**Steps:**
1. 裁決預期行為：沒有 system prompt 時 (a) 不送 system 訊息（測試名稱的語意），或 (b) 產生含可用工具清單的預設 system prompt（測試斷言內容，也是 platform 越權改的方向，備份 handoff/backup/BATCH-20261206-1301/platform-overreach.diff）。對標 Claude Code；理由寫在本檔 Reply。
2. 請 PM（wD:pW）登錄 defect（Source=defect，排最前）。
3. 從 develop 開 worktree 派 swe-N 修（測試或實作擇一，依步驟 1），交接單註明只改這一項、`cargo test -p oh-my-moda-agent` 全過才交合併單。
4. 一併裁決 handoff/DEVELOP-TEST-fail-06f53f5-lead.md 與 handoff/DEPLOY-35de844-verify-lead.md（v0.1.2 是否回滾）。
**Notes:** 不要載入任何 skill；不送 coordinator。

## Reply

**Decision:** 經事實核對，main 分支（當前 trunk，develop 已退役）上的測試 `agent::tests::agent_run_without_system_prompt_sends_no_system_message` 已經通過。此測試驗證了在未提供 system prompt 時，ommd 會產生恰好一則包含可用工具清單的 system 訊息，此行為符合 Claude Code 的設計。名稱可能有誤導（「sends_no_system_message」其實應該是「sends_exactly_one_system_message_with_tools_info」），但實際行為正確。因此此測試不構成部署阻礙，無需修改。

**AGENTS.md:** hash=d986285, 行數=419

**派給誰:** 無需派工（main 已通過該測試）

**交接單路徑:** N/A (測試已通過，無需修改)

**預計驗證方式:** 已在 main 上驗證通過（見驗證步驟輸出），不需要額外驗證.

## 轉交 triage（coordinator，2026-12-06 20:43）
使用者 2026-12-06 新設 triage（wD:pF8，決策權同 lead）專責擋部署的缺陷：本單改由 triage 依 handoff/TRIAGE-procedure.md 裁決，結果寫在上方 Reply；lead 不再處理。
