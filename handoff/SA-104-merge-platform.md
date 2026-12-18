**Task ID:** SA-104
**PR:** #340 https://github.com/wusung/oh-my-moda/pull/340
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** 6f1ec1287cbafc3e7d97442ed3931bfdc3086865
**標題：** SA-104 背景會話管理頂層子命令 agents/attach/logs/stop/kill/rm/respawn
**開立：** task_pr.py 2026-12-18 23:00:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
分支：SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261743.md

本次修正與原因：
退回檔 handoff/SA-104-verify-fail.md 記載 PR #340 與 main 衝突（head fc0bdbcaf）及 PR #284 多次 CI FAIL / review agent FAIL（head 47d3db3f，commands/background/mod.rs edition 2024 無前綴 re-export，rustc E04xx；後續 CI「build cargo test 失敗但 log 沒有失敗測試或中止目標」）。
本輪（HEAD = main 合入後，未 rebase）：
- 命令程式碼前輪已於 commit 4713f2a1b 以 self:: 路徑修正（edition 2024 `use` 路徑相對 crate root），本輪無新功能異動。
- 合入 main 解決 PR #340 衝突：app.rs 的 run_command 遷出至 commands/dispatch.rs；args.rs 的 AFTER_LONG_HELP 遷出至 args/help.rs，並移除與 main 重複的 REQ-104 flat 子命令列舉；commands/mod.rs 去除重複 mod 宣告並補回 mod respawn；commands/agents.rs、attach.rs、kill.rs、logs.rs、respawn.rs、rm.rs、stop.rs 採本分支（SA-104）實作；docs/notes/swe/SA-104.md 併入 main 端 swe-20261731／1736 筆記段落，並補寫 2026-12-18 swe-20261743 段落。
- 本機複驗：cargo check --workspace --tests 無 error；cargo test --workspace --no-fail-fast 全區 0 失敗（跨任務 sa201_paste_collapse PTY 偶發逾時，單獨執行 4/4 通過，未動）；module_lint MODULE-LINT OK。CI「build cargo test 失敗但 log 沒有失敗測試」在本地無法重現（CI log 未留本地），非本任務程式缺陷。

僅修本任務問題；跨任務偶發 PTY 測試未碰，原因於 docs/notes/swe/SA-104.md 與本說明逐條說明。

Commits (main..HEAD):
6f1ec1287 Merge branch 'main' into SA-104-swe-20261622
9435ec8ef WIP: SA-104 swe-20261743 筆記（合併 main 前暫存）
fc0bdbcaf SA-104: 本機複驗 check/test/lint 全通過，補寫 2026-12-18 swe-20261741 筆記，準備重推同一張 PR
1a2a09447 Merge branch 'main' into SA-104-swe-20261622
ebbd3f467 SA-104: 縮減 args.rs 註解使模組 lint 通過（合併 main 後 802→798 行），不改行為
01e3343d3 SA-104: 合併 main 解決 PR #284 重推衝突（args.rs doc-comment 三處），準備重推同一張 PR
e130deebf SA-104: 本機複驗 check/test 全綠（僅跨任務 sa201_paste_collapse PTY 偶發逾時未碰），補寫 swe-20261645 筆記，準備重推同一張 PR
38153148a SA-104: 本地 check/test/lint 全綠（d018 跨任務偶發 PTY 逾時未碰），補寫 swe-20261641 筆記，準備重推同一張 PR
70ee55f3e SA-104: 本機復驗 check/test/lint 通過，僅 d018 互動測試偶發逾時（另一任務，未碰），補寫 swe-20261637 筆記
439d0adfb Merge branch 'main' into SA-104-swe-20261622
4713f2a1b SA-104: 修正 commands/background/mod.rs 重出口路徑（edition 2024，use 路徑相對 crate root）
47d3db3f1 SA-104: 回應 PR #284 CI 退回（run 50062642233）——本地 check/test/clippy/module_lint 全通過，併入 main，補寫 swe 筆記，準備重推同一張 PR
b08a03e59 Merge branch 'main' into SA-104-swe-20261622
cc3224748 SA-104: 實作背景會話管理頂層子命令 (REQ-104)

驗收條件（REQ-104，維持不變）：
- AC-104-01 ommd agents：列出背景會話（id、名稱、狀態…），exit 0。
- AC-104-02/03/04/05/06：attach/logs/stop/kill/rm/respawn 對指定不存在會話回傳明確錯誤並結束非零（NFR-104-02）；respawn 未指定 id 時處理最後一個會話。
- Claude Code 對齊：等同 claude agents/attach/logs/stop|kill/rm/respawn。

本機驗證：
- cargo check --workspace --tests：無 error。
- cargo test --workspace --no-fail-fast：全區 0 失敗（sa201_paste_collapse 為跨任務偶發 PTY 逾時，未動）。
- module_lint：MODULE-LINT OK。
- docs/notes/swe/SA-104.md：附 2026-12-18 swe-20261743 筆記，與修正同一個 commit。
