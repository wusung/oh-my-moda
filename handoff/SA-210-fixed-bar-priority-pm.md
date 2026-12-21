**Task ID:** SA-210-fixed-bar-priority
**From:** coordinator（轉達使用者 2026-12-21 原話）
**To:** pm
**Assignee:** pm wD:pW
**Background:**
- 使用者 2026-12-21 原話：「oy my jet 的c輸入prompt的固定在下方還沒改好」，接著說「這個功能很重要。優先排最上線」。
- 功能：SA-210-fixed-bar，輸入區固定在畫面底部，跟 Claude Code 一樣。實作與驗收的交接單在 lead：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-fixed-bar-user-report-lead.md`。
- 事實：SA-210 目前是 In Progress，不在部署版 0.9.0-rc.4 裡。驗收腳本缺 `.sa210_pty.py`，從來沒有實際驗收過。
**Scope:**
1. 用 Edit 把 backlog 的 SA-210 Priority 調成最高，並在列內註明「使用者 2026-12-21 指定最優先」。
2. 用 release-plan.sh 把 SA-210 排入最近一個要出的版本（v0.9.0 backport，或 v0.10.0；以最快到使用者手上為準），裁決和理由寫在本單 Reply。
3. 開工期間依 SPRINT-FOCUS 原則凍結新 REQ，本項不受凍結影響。
**Reply:**

## Reply
