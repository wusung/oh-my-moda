**Task ID:** SA-104
**PR:** #333 https://github.com/wusung/oh-my-moda/pull/333
**分支：** SA-104-swe-20261726
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
**Head：** 16d1fc322d22694d8824b6678efb9fad662f7fd7
**標題：** SA-104 背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
**開立：** task_pr.py 2026-12-18 21:24:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261726
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261726
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261731.md

Commits (main..HEAD):
16d1fc322 SA-104: 修正 CI lint 違規，將 AFTER_LONG_HELP 與 run_command 遷出 app.rs/args.rs
b816edef2 SA-104: 實作背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn

改動與原因：
- CI lint（job=lint）失敗：SA-104 將分派程式碼直接寫入 app.rs（+21 行→814＞800）與 args.rs（+14 行→814＞800），並把 run_command（+7 個 match 臂→101＞100）留在 app.rs，產生三項 module-baseline.json 不存在的新違規，擋下 PR #333 合入 main。
- 本次修正：將 AFTER_LONG_HELP 遷出至 args/help.rs；將 run_command 遷出至 commands/dispatch.rs，並以 pub(crate) use 重出；commands/mod.rs 字母序註冊 mod dispatch。app.rs 713 行、args.rs 715 行、run_command ≤100 行，皆符合 AGENTS.md 模組上限。
- docs/notes/swe/SA-104.md：新增本輪筆記（結果／根因／教訓）。

驗收條件（REQ-104）：
- AC-104-01 ommd agents：列出背景會話（id、名稱、狀態…），exit 0。
- AC-104-02/03/04/05/06：attach/logs/stop/kill/rm/respawn 對指定不存在會話回傳明確錯誤並結束非零（NFR-104-02）；respawn 未指定 id 時處理最後一個會話。
- Claude Code 對齊：等同 claude agents/attach/logs/stop|kill/rm/respawn。

驗證結果：
- cargo check --workspace --tests：無 error，無新增 warning。
- cargo test --workspace --no-fail-fast：所有目標通過（sa201_paste_collapse 為沙箱間歇性 pty 抖動，單獨執行通過，與本次改動無關）。
- tests/agents.rs：8/8 通過。
- module_lint.py：MODULE-LINT OK。
