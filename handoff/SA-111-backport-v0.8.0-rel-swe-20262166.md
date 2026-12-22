**Task ID:** SA-111-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262166
**Assignee:** rel-swe-20262166
**Background:** 出版 v0.8.0-rc.16 失敗：SA-110-backport-v0.8.0（cb1d4cae6）已先合併到 release/v0.8.0，新增了 `crates/oh-my-moda-ui/src/stdin_gate.rs`；SA-111-backport-v0.8.0（bad177066）也新增了同一個檔，兩邊都新增 `stdin_gate.rs`，造成 `CONFLICT (add/add)`，導致 release.sh 合併回 release/v0.8.0 時衝突，出版失敗。需要把 SA-111 的修正建立在 SA-110 backport 版本的 `stdin_gate.rs` 之上，解決衝突後 seal。
**Scope:** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda`（基底 `ce675cd8a`，分支 `SA-111-backport-v0.8.0`）上只做讓 cherry-pick 恢復的最小衝突解決：
1. 把 SA-110-backport-v0.8.0（cb1d4cae6）的 `stdin_gate.rs` 合併進 SA-111-backport-v0.8.0 worktree（先 cherry-pick 或 merge SA-110-backport-v0.8.0，再解 `stdin_gate.rs` 的 add/add 衝突）。
2. 保留 SA-111 的修正，建立在 SA-110 版本的 `stdin_gate.rs` 之上（兩個版本只差第 61 行註解：SA-111 多了 REQ-092 註解，可合併或保留）。
3. commit 後確保 worktree 乾淨。
**Acceptance Criteria:** `git log -1` 顯示衝突解決後的 commit；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure；`stdin_gate.rs` 無衝突標記。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda status --short` 確認 worktree 乾淨且於分支 `SA-111-backport-v0.8.0`。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda cherry-pick cb1d4cae6`（或 merge SA-110-backport-v0.8.0 分支），解 `crates/oh-my-moda-ui/src/stdin_gate.rs` 的 add/add 衝突，`git add` 後 `git cherry-pick --continue`（或 `git commit`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0/oh-my-moda log --oneline -3`（證據：衝突解決 commit 在分支頂端）。
6. 完成後回報 rel-triage，由 rel-triage 執行 `backport-register.sh --seal SA-111-backport-v0.8.0`，再 forward-merge 到 main。
**Notes:** 完成後 rel-triage 執行 `--seal`；同一修正再從 main 開 `RELEASE-v0.8.0-sa111-cherrypick`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。
