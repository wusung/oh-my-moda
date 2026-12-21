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

**PM 裁決：SA-210-fixed-bar 設為全專案第一優先，歸入 0.10.0。**

理由：使用者 2026-12-21 指定「這個功能很重要。優先排最上線」。v0.9.0-rc.5 出版失敗（SA-203 權限模式回歸、D-060 cherry-pick 衝突等阻塞），v0.9.0 線暫不可用；以最快到使用者手上為準，故將 SA-210 排入 0.10.0，等 v0.10.0 切分支（凍結）後由 release.sh 生效。

**已完成動作：**
1. backlog SA-210 列：Priority `High` → `Highest`，工作流 `lead`，Status `In Progress` → `Pending`（待 swe 接手重做），列內註明「使用者 2026-12-21 指定最優先，優先排最上線」（Edit 工具修改，commit ca220e5bd... 實際為 ca220e5bd 之後的 commit；見下方）。
2. release-plan.sh 執行輸出：
   ```
   （注意：v0.10.0 還沒切 release 分支，不是待正式線；納入要等它切分支（凍結）才生效）
   release.sh --dry-check：RELEASE SKIP v0.8.0 同一狀態 6584c1f 先前出版失敗，等修正；v0.9.0 同一狀態 19a88d7 先前出版失敗，等修正；新版號 v0.10.0 每天 18:00 後才開始整合；
   PLAN OK 納入 ... SA-210@0.10.0 ddbbc037c
   ```
   納入欄現為：`D-035@0.8.0 ... D-082@0.9.0 SA-210@0.10.0`（與先前納入項目並存，未覆蓋）。
3. swe 單 `handoff/SA-210-swe-20262152.md` 已由推進器建立，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262152/oh-my-moda`，由 swe-20262152 接手實作固定底部輸入區並補 sa210_pty.py 驗收腳本。

**SPRINT-FOCUS：** 開工期間凍結新 REQ，本項不受凍結影響（使用者直接指定最優先）。

**PLAN OK**

**Done：** PM 裁決已完成。SA-210-fixed-bar 設為全專案第一優先（Priority Highest，註明「使用者 2026-12-21 指定最優先，優先排最上線」），Status 改 Pending（待 swe 接手重做），歸入 0.10.0（release-plan.sh PLAN OK，commit ddbbc037c，等 v0.10.0 切分支後生效）。swe 單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262152.md`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262152/oh-my-moda`，swe-20262152 接手實作固定底部輸入區並補 sa210_pty.py 驗收腳本。本單結案。
