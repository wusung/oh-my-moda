**Task ID:** D-060-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262176
**Assignee:** rel-swe-20262176
**Background:** 出版 v0.8.0-rc.16 失敗：D-060 backport 分支 D-060-backport-v0.8.0 已完成並 seal（HEAD `3684692370e0`，cherry-pick #514 已解決所有衝突）。下一步 forward-merge 到 main：從 main 開分支 `RELEASE-v0.8.0-d060-cherrypick`，執行 `git cherry-pick -x 3684692370e0` 到 main、commit、cargo check/test 0 failure，開 PR（task_pr.py），合併單 Task ID 欄寫 D-060、分支欄寫 `RELEASE-v0.8.0-d060-cherrypick`，走一般批次。
**Scope:** 主 tree /home/ubuntu/Workspace/oh-my-moda 禁止 git checkout 切分支（guards.md Git Worktree §7），必須用 git worktree 建新 worktree 基於 main，在 worktree 內 cherry-pick 並 commit。不改 `.github/`、`scripts/`、不整檔格式化。
**Acceptance Criteria:** `git log -1` 顯示 cherry-pick 訊息；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure；開 PR 紀錄。
**Artifact Location:** 主 tree /home/ubuntu/Workspace/oh-my-moda（worktree 建於 /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d060-cherrypick/oh-my-moda）
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 確認主 tree 狀態（只有 handoff/ 相關改動，不影響 main）。
2. Bash：`git worktree add -b RELEASE-v0.8.0-d060-cherrypick /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d060-cherrypick/oh-my-moda main`（從 main 建新 worktree）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d060-cherrypick/oh-my-moda && git cherry-pick -x 3684692370e0`；若出現衝突，Edit 解衝突檔，`git add` 後 `git cherry-pick --continue`（證據：`git log -1 --format=%h %s`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d060-cherrypick/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
5. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d060-cherrypick/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
6. 完成後回報 rel-triage，由 rel-triage 或 lead 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-060` 推分支、開 task PR、寫 PR 紀錄（不手寫合併單、不直接執行 gh）。
**Notes:** 完成後由 batch-merge.sh 合併到 main（分支 `RELEASE-v0.8.0-d060-cherrypick`，Task ID 欄 D-060）。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

**作廢：** 來源 PR 已在 main，forward-merge 沒有新內容（rel-triage 2026-12-22，依據見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.16-triage.md Reply）。不開 PR。
