**Task ID:** SA-209
**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**Background:** swe-20261283（wD:pXR）自 07:34 接 SA-209，依派工單步驟 2 確認前置未滿足即停：`crates/oh-my-moda-agent/src/tool/mcp.rs:22,166,181` 仍為「no MCP transport is implemented in this build」（REQ-005 未落地）。swe 只在 pane 回覆、未寫交接單 Reply，分支 0 commit；推進器每 10 分推它一次。它占住唯一 swe 名額（CAP 1），D-019 PR #93 的 verify-fail 修正已排隊約 4 小時。
**Scope:** 裁決 SA-209 去留並釋放名額：(a) 排除／延期 → 交 pm 以 release-plan.sh 照做，backlog 更新；(b) 先派 REQ-005 transport；(c) 其他拆分。swe-20261283 tab 收掉或改派，讓 D-019 修正可開 swe。
**Acceptance Criteria:** 本單 Reply 寫裁決與理由，結尾 `**裁決完成：**`；swe 名額釋放或改派有效工作。
**Notes:** 證據：herdr pane read wD:pXR；`git log main..SA-209-swe-20261283` 為空；patrol.log `verify-fail D-019：SWE-FIX SKIP swe 已達上限 1/1`。

## Reply

裁決：SA-209 排除（延到下一版），不派 swe-20261283 續做；釋放唯一 swe 名額（CAP 1）。

理由：
1. 前置未滿足：REQ-005 MCP stdio transport 未落地（crates/oh-my-moda-agent/src/tool/mcp.rs:22,166,181 仍為 "no MCP transport is implemented in this build"）。SA-209 無法在無 transport 的情況下實作，swe-20261283 已依派工單步驟 2 停工，分支 0 commit，不應勉強續做。
2. 技術做法（REQ-005 transport 是否先派、如何實作、swe 是否應自行實作 transport）屬 Lead/PM 裁決範圍，不列「待使用者裁決」，不由 swe 自行決定。
3. 名額優先：唯一 swe 名額應釋出給 D-019 PR #93（CI FAIL run 49039382950，verify-fail 修正已排隊約 4 小時），讓 D-019 開 swe 在原分支 D-019-swe-20261281 接續同一分支修正。

處置：
- swe-20261283 tab 收掉，釋放唯一 swe 名額，讓 D-019 可開 swe。
- 交 PM 以 release-plan.sh 將 SA-209 backlog 狀態改為 Excluded（延到下一版），並更新 backlog 註記（前置：REQ-005 MCP transport 未落地）。
- 待 REQ-005 transport 落地且 PM 重新排程後，才重新派 SA-209 swe。

**裁決完成：** 2026-12-13 — SA-209 排除/延期，釋放 swe 名額給 D-019 PR #93 verify-fail 修正。
