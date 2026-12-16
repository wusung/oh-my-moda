**Task ID:** SA-082
**PR:** #224 https://github.com/wusung/oh-my-moda/pull/224
**分支：** SA-082-swe-20261519
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261519
**Head：** 70c2a2ffdaff14ee2a271cbe75bbb765085d1057
**標題：** Redo session 子命令不存在 id 回傳非零退出碼（AC-062-06）
**開立：** task_pr.py 2026-12-16 22:38:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-082
分支：SA-082-swe-20261519
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261519
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-swe-20261524.md
前回退回：PR #224 CI FAIL（run 49812940522，job=lint），head f386871d；歸類實作缺陷（SA-082-verify-fail.md）。

git log --oneline main..HEAD：
70c2a2ff SA-082: 修正 PR #224 CI lint 失敗（args.rs 802 行 > FILE_MAX 800）
f386871d SA-082: Redo session attach/logs/stop/kill/rm/respawn 對不存在 id 回傳非零退出碼（AC-062-06）

本次修正與原因：
CI lint 失敗原因：oh-my-moda/crates/oh-my-moda-cli/src/args.rs 802 行 > FILE_MAX 800，且該檔不在 scripts/module-baseline.json 內，構成新違規，擋合入 main 前的 CI。本分支之前已把 commands/args/ 的 ForwardSubagentArgs、AgentPromptArgs 兩個 clap::Args 結構 inline 進 src/args.rs（由 main 的 773 行增至 802 行）。
修正（純搬移，不改行為）：將兩結構移回 commands/args/forward_subagent.rs 與 commands/args/agent_prompt.rs；重建 commands/args/mod.rs 與 commands/mod.rs 的 pub(crate) mod args; 宣告；恢復 commands/agent_prompt.rs 的 use 引用。args.rs 回復 773 行。docs/notes/swe/SA-082.md 追加 2026-12-16 swe-20261524 節（結果／根因／教訓），與修正同一個 commit。

驗證（本機 worktree）：
- cargo check --workspace --tests：通過（exit 0）。
- cargo test --workspace --no-fail-fast：63 通過 1 失敗；唯一失敗為預先存在且與本任務無關的 commands::import::tests::build_plan_codex_extracts_model_from_toml（temp 路徑斷言），未動。
- module_lint：MODULE-LINT OK 193（exit 0）；args.rs 773 行 ≤ 800，不再違規。

驗收條件：AC-062-06 已由 f386871d 修正（ommd session attach/logs/stop/kill/rm/respawn 對不存在 id eprintln 後 exit(1)，測試斷言 .failure()）；本次修正消除 CI lint 阻礙，使 PR #224 能進 merge-guard／CI／review。AC-062-01～05 依 PM 判定不實作（已部署 bin @78bf1e5c 未暴露背景會話子命令），不在此 PR 範圍內。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #224 e5aaa658c1d268f75b3b755fcc7d76d9b78759be（pr_merge.py）
