**Task ID:** SA-090（出版線 backport：v0.8.0-rc.5 阻斷修正）
**From:** triage（出版工作，2026-12-20；依 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.5-triage.md）
**To:** swe-20261908
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-backport-v0.8.0（分支 SA-090-backport-v0.8.0，基底 v0.8.0-rc.4＝ad6ab4dfb；由 backport-register.sh 建立，已存在，不要另開）

**Background：**
- release.sh 出 v0.8.0-rc.5 時 cherry-pick `a01aaa8df`（Merge PR #429，SA-090 Redo）衝突，只衝突兩個檔：`docs/notes/swe/SA-090.md`、`oh-my-moda/tests/acceptance/SA-090.sh`；程式碼 `commands/default.rs` 等自動合併成功。
- 衝突原因：main 上另有兩個非合併 commit 改過這兩個檔，但沒進本線：`dfcb72f7d`（SA-090 筆記）、`854b89776`（qa 驗收腳本）。
- `git diff a01aaa8df main -- docs/notes/swe/SA-090.md oh-my-moda/tests/acceptance/SA-090.sh` 無差異：PR #429 合入後的版本就是 main 現況，衝突一律取 PR #429 合入後的內容。

**Scope：**
1. 在 worktree 執行 `git cherry-pick -x -m 1 a01aaa8df`。
2. 衝突的兩個檔，以 `git checkout a01aaa8df -- docs/notes/swe/SA-090.md oh-my-moda/tests/acceptance/SA-090.sh` 取 PR 合入後版本，`git add` 後 `git cherry-pick --continue`。若有其他檔衝突，停止並在 Reply 回報，不要自行改寫程式碼。
3. 核對：`git diff a01aaa8df HEAD -- oh-my-moda/crates/oh-my-moda-cli docs/notes/swe/SA-090.md oh-my-moda/tests/acceptance/SA-090.sh` 只能有與 SA-090 無關的本線差異（理想為無輸出），貼輸出。
4. 在 worktree 的 oh-my-moda 目錄執行 `cargo check --workspace --tests` 與 `cargo test -p oh-my-moda-cli --test sa090_setup_token`，以及 `cargo test -p oh-my-moda-cli setup_token`，貼結果摘要。
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 a01aaa8df，不需 forward-merge）。

**完工：** commit 後在下方 Reply 寫 commit hash 與驗證輸出摘要；triage 收到後執行 `backport-register.sh --seal SA-090-backport-v0.8.0`。

## Reply
