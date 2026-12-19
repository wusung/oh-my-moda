**Task ID:** SA-103（出版線 backport：v0.8.0-rc.5 阻斷修正，第 2 件）
**From:** triage（出版工作，2026-12-20；依 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.5-triage.md）
**To:** swe-20261908（沿用你的 tab；本單的 worktree 不同，一律用下方絕對路徑）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-103-backport-v0.8.0（分支 SA-103-backport-v0.8.0，基底 v0.8.0-rc.4＝ad6ab4dfb；已由 backport-register.sh 建立，不要另開）

**Background：**
- release.sh 出 v0.8.0-rc.5 時 cherry-pick `5905694f1`（Merge PR #433，SA-103 `--cloud` Redo）衝突，只衝突 `scripts/module-baseline.json` 一行：PR 把 `app.rs::async_main` 從 542 降到 485，本線的值是 571。程式碼（app.rs、cloud_session.rs 等）自動合併。
- baseline 是上限，本線保留 571 不會讓 lint 變嚴；backport 分支不得改 `scripts/`。所以衝突一律取本線（HEAD）版本，backport commit 不含 `scripts/` 改動。

**Scope：**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-103-backport-v0.8.0 cherry-pick -x -m 1 5905694f1`。
2. 衝突的 `scripts/module-baseline.json`：`git -C <worktree> checkout HEAD -- scripts/module-baseline.json`，`git add` 後 `git -C <worktree> cherry-pick --continue`。若有其他檔衝突，停止並在 Reply 回報，不要自行改寫程式碼。
3. 核對（貼輸出）：
   - `git -C <worktree> diff --stat HEAD~1 HEAD -- scripts/` 必須無輸出；
   - `git -C <worktree> diff 5905694f1 HEAD -- oh-my-moda/crates/oh-my-moda-cli/src/cloud_session.rs oh-my-moda/crates/oh-my-moda-cli/src/cloud_session oh-my-moda/crates/oh-my-moda-cli/tests/sa103_cloud.rs` 應無輸出；
   - app.rs 的差異說明：只能是本線未含的其他任務（說明是哪些）。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-103-backport-v0.8.0/oh-my-moda 執行 `cargo check --workspace --tests`、`cargo test -p oh-my-moda-cli --test sa103_cloud`、`cargo test -p oh-my-moda-cli cloud_session`，以及 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-103-backport-v0.8.0/scripts/py/module_lint.py`（確認 async_main 不超過本線 baseline 571），貼結果摘要。
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 5905694f1，不需 forward-merge）。

**完工：** commit 後在下方 Reply 寫 commit hash 與驗證摘要；triage 收到後執行 `backport-register.sh --seal SA-103-backport-v0.8.0`。

## Reply
