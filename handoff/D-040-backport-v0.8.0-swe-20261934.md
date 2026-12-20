**Task ID:** D-040（出版線 backport：v0.8.0-rc.7 預先處理）
**From:** triage（出版工作，2026-12-20；依 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.7-triage.md）
**To:** swe-20261934
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-040-backport-v0.8.0（分支 D-040-backport-v0.8.0，基底 v0.8.0-rc.6；已由 backport-register.sh 建立，不要另開）

**Background：** triage 以拋棄式 worktree 照 rc.7 挑入順序模擬，`cherry-pick -m 1 051006f`（Merge PR #442，D-040）只有一個衝突：`oh-my-moda/crates/oh-my-moda-agent/tests/code_review_gh_test.rs` 為 DU（本線不存在、PR 有修改）。這個測試檔是 SA-294（/code-review，屬 v0.9.0）新增的，本線沒有 code_review 功能，D-040 只是順帶改了它。其餘 14 檔自動合併。

**Scope：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-040-backport-v0.8.0 cherry-pick -x -m 1 051006f`。
2. 解衝突：`git -C <wt> rm oh-my-moda/crates/oh-my-moda-agent/tests/code_review_gh_test.rs`（本線不帶這個檔），再 `git -C <wt> cherry-pick --continue`。每個 git 指令單獨一行執行。若出現其他衝突，停止並在 Reply 回報。
3. 核對（貼輸出）：`git -C <wt> diff --stat HEAD~1 HEAD -- scripts/ .github/` 無輸出；`git -C <wt> diff --stat HEAD~1 HEAD` 列出改動檔。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/D-040-backport-v0.8.0/oh-my-moda 執行 `cargo check --workspace --tests`，以及 PR #442 改到的測試：`cargo test -p oh-my-moda-cli --test auth_status`、`cargo test -p oh-my-moda-cli setup_token`、`cargo test -p oh-my-moda-agent auth`，再跑 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-040-backport-v0.8.0/scripts/py/module_lint.py`，貼結果摘要。
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 051006f）。推進器若要求 `task_pr.py open`，不要照做。

**完工：** commit 後在下方 Reply 寫 commit hash 與驗證摘要；triage 收到後執行 `backport-register.sh --seal D-040-backport-v0.8.0`。

## Reply
