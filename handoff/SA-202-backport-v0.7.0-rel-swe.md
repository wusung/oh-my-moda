**Task ID:** SA-202-backport-v0.7.0-rel-swe
**From:** triage（rel-triage）
**To:** swe-N
**Assignee:** swe-N
**Background:** 出版 v0.7.0-rc.1 失敗，卡出版（唯一擋 v0.7.0 這條版號線）。release.sh 在 release/v0.7.0 上執行 `git cherry-pick 98b378f`（SA-202，Merge pull request #286）到 release/v0.7.0 衝突（需要 backport 分支 SA-202-backport-v0.7.0，從 cut/v0.7.0 開）。SA-070 已回排除並 seal（c3e7d33eef18），read-only --plan-picks 顯示 v0.7.0-rc.1 picks=2（SA-202 98b378f、SA-203 bf49153）reverts=1（SA-070 4f380db），SA-070 backport 已登記 head=c3e7d33eef18。現在先處理 SA-202 衝突，SA-203 視 release.sh 下一輪結果再處理。
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-backport-v0.7.0（基底切點 main 7605b1f，已由 backport-register.sh 建立，branch 為 SA-202-backport-v0.7.0，head 登記中）
**Scope:** 只做讓本線恢復的最小修正（解決 cherry-pick 98b378f 衝突並 commit），不寫合併單、不合併 main，不改 .github/、scripts/，非新增檔單檔 ≤300 行，不直接執行 gh，不 prompt 自己。
**Steps:**
1. Read 交接單本檔（本檔）與 worktree 狀態：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-backport-v0.7.0 status --short`、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-backport-v0.7.0 branch --show-current`
2. 在 worktree 執行 cherry-pick：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-backport-v0.7.0 cherry-pick 98b378f`，若衝突則手動解決（Edit 改檔），`git -C ... add` 所有衝突檔，`git -C ... cherry-pick --continue`，commit（訊息必含 Task ID，例如 `SA-202 backport v0.7.0: cherry-pick 98b378f on release/v0.7.0`）
3. commit 完成後回覆本單 Reply，附 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-backport-v0.7.0 log --oneline -3` 與 `git -C ... status --short` 證據；triage 會執行 `backport-register.sh --seal SA-202-backport-v0.7.0`
**Notes:** 出版阻斷優先（TRIAGE-procedure.md §12 步驟 0）；只做讓本線恢復的最小修正；不得改 .github/、scripts/；非新增檔單檔 ≤300 行；不直接執行 gh；不 prompt 自己。
