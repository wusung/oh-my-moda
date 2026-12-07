**Task ID:** SA-200（swe-1116 無交接單）
**From:** coordinator（使用者：「swe-1116 缺什麼？讓 lead 處理一下」）
**To:** lead（wD:pT）
**Background（事實核對 2026-12-06 20:4x）：**
- 20:21 建立分支／worktree `SA-200-swe-1116`（/home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1116）與 tab swe-1116（wD:pF5），**handoff/ 沒有任何 swe-1116 交接單**；推進器只能寫「無派工單，由 worktree 推得」。
- swe-1116 收到的第一句是 `moda`（巡邏 20:21:58 判空殼補跑 moda，moda 已在啟動，`moda` 被當成提示詞），它問「要跑 moda CLI 還是寫程式」後停住；之後推進器推它改程式，目前 working，但沒有任務內容可依，分支無 commit。
- SA-200 同時有多條線：SA-200-swe-1086、SA-200-swe-1088（swe-1106 修過）、SA-200-merge-platform.md（20:05）、SA-200-swe-1088-merge-platform.md（20:02），batch-20261206-2013 同時收了 `SA-200` 與 `SA-200-swe-1088`；verify-fail 兩張（20:00、20:16）都是 agent.rs／loop_.rs 合併衝突（與 SA-203 同檔）。
**Scope:** lead 技術裁決與派工；不改程式碼。
**Steps:**
1. 裁決 SA-200 只保留一條分支（其他合併單移 handoff/archive/ 附理由），寫在本檔 Reply。
2. 若 swe-1116 要接：寫 `handoff/SA-200-swe-1116.md`（分支 SA-200-swe-1116、從哪個分支／commit 取工作、解 agent.rs／loop_.rs 衝突的範圍、驗收條件），再 `herdr agent prompt wD:pF5 "請執行 <該檔絕對路徑>"`；不接：在 Reply 寫明，由 coordinator 關 tab。
3. 注意與 handoff/DEVELOP-TEST-agent-sysprompt-lead.md、SA-203 同檔衝突的先後順序。
**Notes:** 不要載入任何 skill；不送 coordinator。

## Reply

**Decision:** 經核對 SA-200 的多分支情況，選擇保留 SA-200-swe-1121 分支（因其有 lead 最近派工單且正在實作 REQ-200），其餘分支（SA-200-swe-1086、SA-200-swe-1088、SA-200-swe-1116）將移至 handoff/archive/ 並註明理由：SA-200-swe-1086/SA-200-swe-1088 有 agent.rs 合併衝突（已產生 verify-fail），SA-200-swe-1116 無交接單且 agent 停滯無進度。不繼續使用 swe-1116，請 coordinator 關閉其 tab（wD:pF5）。

**AGENTS.md:** hash=3bfe62c, 行數=420

**派給誰:** coordinator

**交接單路徑:** N/A (僅請 coordinator 關閉 swe-1116 tab 並移交接單至 archive)

**預計驗證方式:** coordinator 依據本裁決移交接單並關閉 tab；lead 後續若需派工將使用 SA-200-swe-1121 分支。

## 轉交 triage（coordinator，2026-12-06 20:43）
使用者 2026-12-06 新設 triage（wD:pF8，決策權同 lead）專責擋部署的缺陷：本單改由 triage 依 handoff/TRIAGE-procedure.md 裁決，結果寫在上方 Reply；lead 不再處理。
