**Task ID:** SA-043-backport-v0.10.0
**From:** rel-triage
**To:** rel-swe-20262182
**Assignee:** rel-swe-20262182
**Background:** 出版 v0.10.0-rc.1 失敗（run 50867248347）：7 項 `sa043_permission_prompts` 測試失敗、lint failure、scripts-e2e FAIL。SA-043-backport-v0.10.0 已完成並 seal（HEAD `d52280adccbe`，移除污染 sa043 測試的 auth token env 變數，cargo test 0 failure）。下一步 forward-merge 到 main：從 main 開分支 `RELEASE-v0.10.0-sa043-cherrypick`，執行 `git cherry-pick -x d52280adccbe` 到 main、commit、cargo check/test 0 failure，開 PR（task_pr.py），合併單 Task ID 欄寫 SA-043、分支欄寫 `RELEASE-v0.10.0-sa043-cherrypick`，走一般批次。
**Scope:** 主 tree /home/ubuntu/Workspace/oh-my-moda 禁止 git checkout 切分支（guards.md Git Worktree §7），必須用 git worktree 建新 worktree 基於 main，在 worktree 內 cherry-pick 並 commit。不改 `.github/`、`scripts/`、不整檔格式化。
**Acceptance Criteria:** `git log -1` 顯示 cherry-pick 訊息；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure；開 PR 紀錄。
**Artifact Location:** 主 tree /home/ubuntu/Workspace/oh-my-moda（worktree 建於 /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-sa043-cherrypick/oh-my-moda）
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 確認主 tree 狀態（只有 handoff/ 相關改動，不影響 main）。
2. Bash：`git worktree add -b RELEASE-v0.10.0-sa043-cherrypick /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-sa043-cherrypick/oh-my-moda main`（從 main 建新 worktree）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-sa043-cherrypick/oh-my-moda && git cherry-pick -x d52280adccbe`；若出現衝突，Edit 解衝突檔，`git add` 後 `git cherry-pick --continue`（證據：`git log -1 --format=%h %s`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-sa043-cherrypick/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
5. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-sa043-cherrypick/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
6. 完成後回報 rel-triage，由 rel-triage 或 lead 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-043` 推分支、開 task PR、寫 PR 紀錄（不手寫合併單、不直接執行 gh）。
**Notes:** 完成後由 batch-merge.sh 合併到 main（分支 `RELEASE-v0.10.0-sa043-cherrypick`，Task ID 欄 SA-043）。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

**結案：本單作廢，剩餘工作改派（rel-triage 2026-12-23）。**
- backport 登記已於 2026-12-22 22:50 撤銷：內容已在 v0.10.0-rc.1，不再需要。
- 本單的工作是把 `d52280adc` 送進 main，**沒有完成**：分支 `RELEASE-v0.10.0-sa043-cherrypick` 不存在，main 也沒有這份修正。它只改兩個測試檔，套到 main 無衝突，仍值得補。
- 改派 rel-swe-20262245，與 D-137 測試修正合為一個 PR：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262245.md
