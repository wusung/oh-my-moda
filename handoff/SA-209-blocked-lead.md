**Task ID:** SA-209
**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**Background:** swe-20261283（wD:pXR）自 07:34 接 SA-209，依派工單步驟 2 確認前置未滿足即停：`crates/oh-my-moda-agent/src/tool/mcp.rs:22,166,181` 仍為「no MCP transport is implemented in this build」（REQ-005 未落地）。swe 只在 pane 回覆、未寫交接單 Reply，分支 0 commit；推進器每 10 分推它一次。它占住唯一 swe 名額（CAP 1），D-019 PR #93 的 verify-fail 修正已排隊約 4 小時。
**Scope:** 裁決 SA-209 去留並釋放名額：(a) 排除／延期 → 交 pm 以 release-plan.sh 照做，backlog 更新；(b) 先派 REQ-005 transport；(c) 其他拆分。swe-20261283 tab 收掉或改派，讓 D-019 修正可開 swe。
**Acceptance Criteria:** 本單 Reply 寫裁決與理由，結尾 `**裁決完成：**`；swe 名額釋放或改派有效工作。
**Notes:** 證據：herdr pane read wD:pXR；`git log main..SA-209-swe-20261283` 為空；patrol.log `verify-fail D-019：SWE-FIX SKIP swe 已達上限 1/1`。

## Reply
