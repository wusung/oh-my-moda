**Task ID:** SA-104
**PR:** #333 https://github.com/wusung/oh-my-moda/pull/333
**分支：** SA-104-swe-20261726
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
**Head：** 8340b8195235d5700a61df828c3fb9608d086dc5
**標題：** SA-104 背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
**開立：** task_pr.py 2026-12-18 21:55:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
分支：SA-104-swe-20261726
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261736.md

本次修正與原因：
PR #333 與 main 衝突（head b816edef2），GitHub 無法合併，且沒有開著的 swe tab 負責此分支（SA-104-verify-fail.md：「分支 `SA-104-swe-20261726` 的 PR #333 與 main 衝突，GitHub 無法合併；沒有開著的 swe tab 負責此分支」）。已在 worktree 執行 `git merge main`（不 rebase），並以 Edit 解決三檔衝突：
- app.rs：移除與 main 衝突的內建 run_command，維持以 pub(crate) use 引入 commands/dispatch.rs 的版本（SA-104 background 子命令 agents/attach/logs/stop/kill/rm/respawn 分發）。
- args.rs：Commands 列舉同時保留 main 的 Recap 與 SA-104 的 Respawn/Rm，並依字母序。
- commands/mod.rs：模組註冊同時包含 recap／respawn／rm（字母序）。
- commands/dispatch.rs：補上 Commands::Recap 分支，使 match 比對詳盡。

驗收條件（REQ-104）：
- AC-104-01 ommd agents：列出背景會話（id、名稱、狀態…），exit 0。
- AC-104-02/03/04/05/06：attach/logs/stop/kill/rm/respawn 對指定不存在會話回傳明確錯誤並結束非零（NFR-104-02）；respawn 未指定 id 時處理最後一個會話。
- Claude Code 對齊：等同 claude agents/attach/logs/stop|kill/rm/respawn。

本機驗證：
- cargo check --workspace --tests：無 error。
- cargo test --workspace --no-fail-fast：d018_input_echo 與 sa201_paste_collapse 在全區並行時瞬態失敗，個別執行皆 4/4 通過（已知沙箱 pty 瞬態，與本次改動無關）。
- module_lint：MODULE-LINT OK。
- docs/notes/swe/SA-104.md：附 2026-12-18 swe-20261736 筆記（結果／根因／教訓），與修正同一個 commit。

Commits (main..HEAD):
8340b8195 SA-104: 解決與 main 的合併衝突，重推 PR #333
16d1fc322 SA-104: 修正 CI lint 違規，將 AFTER_LONG_HELP 與 run_command 遷出 app.rs/args.rs
b816edef2 SA-104: 實作背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
