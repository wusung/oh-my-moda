**Task ID:** SA-039-backport-v0.7.0-rel-swe
**From:** triage（rel-triage）
**To:** swe-N
**Assignee:** swe-N
**Background:** 出版 v0.7.0-rc.1 因 cherry-pick a027d9f（SA-039，Merge pull request #292）到 release/v0.7.0 衝突（需要 backport 分支 SA-039-backport-v0.7.0，從 cut/v0.7.0 開）。SA-070（c3e7d33eef18）、SA-202（810da45a874d）、SA-203（0d69a1a7cc25）三個 backport 已完成 seal，--plan-picks 0.7.0 顯示 picks=4 reverts=0，SA-039 仍列 PICK a027d9f，需以 backport 取代。
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-backport-v0.7.0（基底切點 main 7605b1f，已由 backport-register.sh 建立，branch 為 SA-039-backport-v0.7.0，head 登記中）
**Scope:** 只做讓本線恢復的最小修正（解決 cherry-pick a027d9f 衝突並 commit），不寫合併單、不合併 main，不改 .github/、scripts/，非新增檔單檔 ≤300 行，不直接執行 gh，不 prompt 自己。
**Steps:**
1. Read 交接單本檔（本檔）與 worktree 狀態：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-backport-v0.7.0 status --short`、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-backport-v0.7.0 branch --show-current`
2. 在 worktree 執行 cherry-pick：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-backport-v0.7.0 cherry-pick a027d9f`，若衝突則手動解決（Edit 改檔），`git -C ... add` 所有衝突檔，`git -C ... cherry-pick --continue`，commit（訊息必含 Task ID，例如 `SA-039 backport v0.7.0: cherry-pick a027d9f on release/v0.7.0`）
3. commit 完成後回覆本單 Reply，附 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-backport-v0.7.0 log --oneline -3` 與 `git -C ... status --short` 證據；triage 會執行 `backport-register.sh --seal SA-039-backport-v0.7.0`
**Notes:** 出版阻斷優先（TRIAGE-procedure.md §12 步驟 0）；只做讓本線恢復的最小修正；不得改 .github/、scripts/；非新增檔單檔 ≤300 行；不直接執行 gh；不 prompt 自己。
