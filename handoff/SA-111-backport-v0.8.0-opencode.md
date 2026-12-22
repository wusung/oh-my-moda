**Task ID:** SA-111-backport-v0.8.0（v0.8.0-rc.16 出版阻斷；使用者「所有的資料都先處理 0.8.0」＝第一優先）
**From:** coordinator
**To:** opencode（tab「opencode」，wD:p2K2），代替 rel-swe
**Background:**
- v0.8.0-rc.16 從 03:54 到 09:38 連續失敗：`SA-111：合併 backport 分支 SA-111-backport-v0.8.0 衝突`，`CONFLICT (add/add): oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs`。log：`/home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.8.0.log`。
- rel-swe-20262166 已把 SA-111 backport 重做成 2a6bc86df（合進 main 的 #528 SA-110），也已封存，**09:38 仍然衝突**：衝突的對象不是 main 版的 SA-110。
- 登記檔：`~/.local/state/oh-my-moda/release/backports`（只讀）。v0.8.0 線上的 backport 有 SA-110、SA-100、D-060、SA-210 等，release.sh 依序把它們合進 `release/v0.8.0`（基底 `v0.8.0-rc.15`＝ce675cd8a）。
**Worktree：** 修正只在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0`（分支 `SA-111-backport-v0.8.0`）。重現請自己另開暫存 worktree，例如 `git -C /home/ubuntu/Workspace/oh-my-moda worktree add --detach /tmp/claude-1000/sa111-repro v0.8.0-rc.15`，用完 `git worktree remove`。**不要動 `release/v0.8.0` 分支和主 tree。**
**Steps：**每步附實際輸出。
1. 讀 log 的 85～120 行，記下 SA-111 之前已經合進去的每個 backport 和 cherry-pick（順序和 sha）。
2. 在暫存 worktree 從 v0.8.0-rc.15 依同樣順序 `git merge --no-ff <登記 head>`／`git cherry-pick -x -m 1 <sha>`，一直做到 SA-111 前一步，再 `git merge --no-ff 2a6bc86df` 重現衝突。用 `git log --oneline --all -- oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs` 和 `git show <sha>:…/stdin_gate.rs` 找出是哪一個 commit 先在線上加了不同版本的 `stdin_gate.rs`。
3. 在 SA-111 backport worktree 修：先 `git merge --no-ff <第 2 步找到的那個 backport 分支或 commit>`，解 `stdin_gate.rs` 衝突（同時保留兩邊的功能），commit。
4. 在暫存 worktree 再試一次 `git merge --no-ff <新的 SA-111 head>`，要能無衝突合併。附輸出。
5. 在 SA-111 backport worktree 的 `oh-my-moda/` 下跑 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast 2>&1 | rg 'test result: FAILED|^error' || echo 0-failures`（跑之前 `pgrep -c cargo`，≥2 就等）。
6. 不 push、不開 PR、不 seal、不改 `scripts/`、`.github/`、`.claude/`。Reply 寫：衝突來源 commit、新的 head hash、第 4、5 步輸出。封存由 coordinator 交 rel-triage 執行。
**Reply:**
