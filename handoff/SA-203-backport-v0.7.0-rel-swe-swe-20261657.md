**Task ID:** SA-203-backport-v0.7.0-rel-swe（出版阻斷單搶佔）
**From:** 推進器（出版阻斷單搶佔，swe-20261653 SA-119 被搶佔）
**To:** swe-20261657
**Assignee:** swe-20261657
**Background:** 出版 v0.7.0-rc.1 因 cherry-pick bf49153（SA-203，Merge pull request #287）到 release/v0.7.0 衝突（需要 backport 分支 SA-203-backport-v0.7.0，從 cut/v0.7.0 開）。SA-070（c3e7d33eef18）與 SA-202（810da45a874d）已 seal，--plan-picks 0.7.0 顯示 picks=3 reverts=0，SA-203 仍列 PICK bf49153，需以 backport 取代。SA-119（swe-20261653）因出版阻斷被搶佔，半成品 diff 已備份至 handoff/backup/SA-119/，tab wD:t1NJ 與 wD:t1NK 已關閉，backlog SA-119 已退回 Pending 並註記「被出版阻斷 SA-203-backport-v0.7.0-rel-swe 搶佔」。
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0（已由 backport-register.sh 建立，branch 為 SA-203-backport-v0.7.0，head 登記中，工作目錄乾淨）
**Scope:** 只做讓本線恢復的最小修正（解決 cherry-pick bf49153 衝突並 commit），不寫合併單、不合併 main，不改 .github/、scripts/，非新增檔單檔 ≤300 行，不直接執行 gh，不 prompt 自己。
**Steps:**
1. Read 交接單本檔（本檔）與 worktree 狀態：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0 status --short`、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0 branch --show-current`
2. 在 worktree 執行 cherry-pick：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0 cherry-pick bf49153`，若衝突則手動解決（Edit 改檔），`git -C ... add` 所有衝突檔，`git -C ... cherry-pick --continue`，commit（訊息必含 Task ID，例如 `SA-203 backport v0.7.0: cherry-pick bf49153 on release/v0.7.0`）
3. commit 完成後回覆本單 Reply，附 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0 log --oneline -3` 與 `git -C ... status --short` 證據；triage 會執行 `backport-register.sh --seal SA-203-backport-v0.7.0`
**Notes:** 出版阻斷優先（TRIAGE-procedure.md §12 步驟 0）；只做讓本線恢復的最小修正；不得改 .github/、scripts/；非新增檔單檔 ≤300 行；不直接執行 gh；不 prompt 自己；不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不送 coordinator。

## Reply

被搶佔的 swe／任務與理由：
- swe-20261653（SA-119，REVIEW.md support in /code-review，REQ-110，優先序 Medium，0 commits）：tab wD:t1NJ（殘留）與 wD:t1NK（active）已關閉；半成品 diff 已備份至 handoff/backup/SA-119/（diff.patch 1380 bytes，status.txt 177 bytes）；backlog SA-119 已退回 Pending，Notes 註記「被出版阻斷 SA-203-backport-v0.7.0-rel-swe 搶佔」（2026-12-18）。
- 搶佔對象：swe-20261657（tab wD:t1NV，pane wD:p1QE，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.7.0，branch SA-203-backport-v0.7.0）。
- 理由：SA-203-backport-v0.7.0-rel-swe 為出版阻斷單（v0.7.0-rc.1 cherry-pick bf49153 衝突），依 TRIAGE-procedure.md §12 步驟 0 出版阻斷優先，swe 名額 4/4 已滿，依 skill reference/roles.md lead「出版阻斷單搶佔 swe 名額」規則，15 分鐘內搶佔；建議對象為非出版阻斷、優先序最低、同優先序 commit 數最少者（SA-119 Medium 0 commits）。
