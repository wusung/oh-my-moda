**Task ID:** SA-210
**PR:** #219 https://github.com/wusung/oh-my-moda/pull/219
**分支：** SA-210-swe-20261510
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
**Head：** 1ac3b56d92596c49f473d207ddd86365a867f136
**標題：** SA-210 Interactive layout alignment (fixed bottom bar)
**開立：** task_pr.py 2026-12-16 22:17:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20261510
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
PR: #219（同一張 PR 重推，修正後重新 review）

本次修正與原因：
- CI lint job FAIL（merge-guard 擋下 PR #219）：oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs::interactive_loop 289 行 > 基準 277 行，觸發 AGENTS.md 模組化單一函式 ≤ 100 行上限（SA-210-verify-fail.md「重驗：PR #219 CI FAIL（run 49805248792）」）。
- 修正：將 interactive_loop 內的目前目錄顯示與底部提示符／狀態列印表拆為 current_dir_display() 與 repl_bottom_prompt() 兩個輔助函式，interactive_loop 從 289 行縮為 266 行，落在基準與上限內。
- render::input_prompt 已在 80470a3a 改回 ASCII `> `，符合 REQ-207 FR-207-03／09、AC-207-03／09（PM 釐清 2026-12-16，不變更 REQ-207，不改為 ❯ 或其他 Unicode 字元）。

git log --oneline main..HEAD:
1ac3b56d SA-210: 拆分 interactive_loop 輔助函式，使單一函式落在模組化上限
80470a3a SA-210: 將 render::input_prompt 輸入提示符從 ❯ 改回 ASCII >，符合 REQ-207 FR-207-03／09 與 AC-207-03／09
95c5a8a8 SA-210: 互動佈局固定底部區（❯ 輸入列、● 助手回應、分隔線與狀態列）

驗收條件（REQ-207 AC-207-01 ~ AC-207-13）：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：全綠（0 failed）

只修本任務的問題，不動與提示符無關的檔案。
筆記：docs/notes/swe/SA-210.md 2026-12-16 swe-20261521 節（與修正同一個 commit 1ac3b56d）。
