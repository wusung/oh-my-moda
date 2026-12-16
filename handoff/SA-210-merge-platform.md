**Task ID:** SA-210
**PR:** #219 https://github.com/wusung/oh-my-moda/pull/219
**分支：** SA-210-swe-20261510
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
**Head：** 80470a3abc3ce06c6b7ee5d0813f949a0b78c5a4
**標題：** SA-210 Interactive layout alignment (fixed bottom bar)
**開立：** task_pr.py 2026-12-16 21:14:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20261510
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20261515.md
PR: #219（同一張 PR 重推，修正後重新 review）

本次修正與原因：
- crates/oh-my-moda-cli/src/render.rs：render::input_prompt 輸入提示符從 `❯ ` 改回 ASCII `> `（移除 console::measure_text_width 分支，只保留 `> `），使提示符與 REQ-207 FR-207-03／FR-207-09、AC-207-03／AC-207-09 一致（PM 釐清 2026-12-16 21:06）。不變更 REQ-207；不將提示符改為 `❯ ` 或其他 Unicode 字元（FR-207-10 不客製化原則）。
- docs/notes/swe/SA-210.md：補寫 2026-12-16 swe-20261515 筆記節（結果／根因／教訓），與修正同一個 commit。

只修本任務的問題，不動與提示符無關的檔案。

git log --oneline main..HEAD:
80470a3a SA-210: 將 render::input_prompt 輸入提示符從 ❯ 改回 ASCII >，符合 REQ-207 FR-207-03／09 與 AC-207-03／09
95c5a8a8 SA-210: 互動佈局固定底部區（❯ 輸入列、● 助手回應、分隔線與狀態列）

驗收條件（REQ-207 AC-207-01 ~ AC-207-13）：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：全綠（0 failed）
