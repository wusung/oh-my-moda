**Task ID:** SA-104
**PR:** #338 https://github.com/wusung/oh-my-moda/pull/338
**分支：** SA-104-swe-20261726
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
**Head：** 435d06fbb49185501c660fb364d6bd3b50164961
**標題：** SA-104 背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
**開立：** task_pr.py 2026-12-18 22:08:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
分支：SA-104-swe-20261726
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261738.md

本次修正與原因：
PR #333 先前兩度退回（SA-104-verify-fail.md）：「CI FAIL 50297840871 job=lint」與「分支 `SA-104-swe-20261726` 的 PR #333 與 main 衝突，GitHub 無法合併；沒有開著的 swe tab 負責此分支」。本輪：
- 已將目前 main 合入分支（不 rebase），`git merge main` 自動可合，無衝突（commit 435d06fbb）；
- `commands/background/mod.rs` 已不含無前綴 re-export（舊 head 的 E04xx review failure 項目不再存在；`cargo check` 無錯誤）；
- `module_lint.py` 回傳 MODULE-LINT OK（app.rs/args.rs/run_command lint 違規已於 16d1fc322 遷出至 commands/dispatch.rs、args/help.rs）；
- 補寫 docs/notes/swe/SA-104.md `## 2026-12-18 swe-20261738` 節（結果／根因／教訓，與修正同一個 commit）。
僅修本任務問題；未動其他任務範圍。

驗收條件（REQ-104）：
- AC-104-01 ommd agents：列出背景會話（id、名稱、狀態…），exit 0。
- AC-104-02/03/04/05/06：attach/logs/stop/kill/rm/respawn 對指定不存在會話回傳明確錯誤並結束非零（NFR-104-02）；respawn 未指定 id 時處理最後一個會話。
- Claude Code 對齊：等同 claude agents/attach/logs/stop|kill/rm/respawn。

本機驗證：
- cargo check --workspace --tests：無 error。
- cargo test --workspace --no-fail-fast：全區 0 失敗。
- module_lint：MODULE-LINT OK。
- docs/notes/swe/SA-104.md：附 2026-12-18 swe-20261738 筆記，與修正同一個 commit。

Commits (main..HEAD):
435d06fbb SA-104: 合入 main 解決 PR #333 與 main 的合併衝突
3eb028aa6 SA-104: 補寫 2026-12-18 swe-20261738 筆記（CI lint 與 main 衝突退回分析）
8340b8195 SA-104: 解決與 main 的合併衝突，重推 PR #333
16d1fc322 SA-104: 修正 CI lint 違規，將 AFTER_LONG_HELP 與 run_command 遷出 app.rs/args.rs
b816edef2 SA-104: 實作背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
