**Task ID:** SA-210
**PR:** #219 https://github.com/wusung/oh-my-moda/pull/219
**分支：** SA-210-swe-20261510
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
**Head：** 052182f475e515f5123c0b40c16b8c8a6611b9ee
**標題：** SA-210: 修正 CI lint job=lint FAIL（interactive_loop 拆分輔助函式）並簽記根因教訓
**開立：** task_pr.py 2026-12-16 23:06:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20261510
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
PR: #219（同一張 PR 重推，修正後重新 review）

本次修正與原因：
- CI lint job FAIL（merge-guard 擋下 PR #219，SA-210-verify-fail.md「重驗：PR #219 CI FAIL（run 49817739093）」：CI FAIL 49817739093 job=lint）。
  - 程式碼修正（已在 1ac3b56d）：將 interactive_loop 內的目前目錄顯示與底部提示符／狀態列印表拆為 current_dir_display() 與 repl_bottom_prompt() 兩個輔助函式，interactive_loop 從 289 行縮為 266 行，落在 AGENTS.md 單一函式 ≤ 100 行上限與基準 277 行內。module_lint --base main：MODULE-LINT OK 185；bash_lint main..HEAD：BASH-LINT OK 3。
  - 本機驗證（swe worktree，cargo_gate 僅放行 check/test）：cargo check --workspace--tests 通過；cargo test --workspace--no-fail-fast 全綠（0 failed）。cargo clippy 僅在 GitHub Actions 執行（cargo_gate 擋本機 clippy），以 CI 作為最終判定。
- render::input_prompt 已在 80470a3a 改回 ASCII `>`，符合 REQ-207 FR-207-03／09、AC-207-03／09（PM 釐清 2026-12-16，不變更 REQ-207）。
- 本次 commit 052182f4 簽記 docs/notes/swe/SA-210.md 的 CI lint 失敗根因與教訓（swe-20261526 節）。

git log --oneline main..HEAD:
052182f4 SA-210: 簽記 CI lint job=lint FAIL（PR #219）根因與教訓（swe-20261526）
1ac3b56d SA-210: 拆分 interactive_loop 輔助函式，使單一函式落在模組化上限
80470a3a SA-210: 將 render::input_prompt 輸入提示符從 ❯ 改回 ASCII >，符合 REQ-207 FR-207-03／09 與 AC-207-03／09
95c5a8a8 SA-210: 互動佈局固定底部區（❯ 輸入列、● 助手回應、分隔線與狀態列）

驗收條件（REQ-207 AC-207-01 ~ AC-207-13）：
- cargo check --workspace--tests：通過
- cargo test --workspace--no-fail-fast：全綠（0 failed）

只修本任務的問題，不動與提示符無關的檔案。
筆記：docs/notes/swe/SA-210.md 2026-12-16 swe-20261526 節（與修正同一個 commit 052182f4）。

**已合入：** PR #219 062ce2df112a9420026c445d9b7fc0538b5b25fd（pr_merge.py）
