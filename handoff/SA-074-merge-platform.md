**Task ID:** SA-074
**PR:** #243 https://github.com/wusung/oh-my-moda/pull/243
**分支：** SA-074-swe-20261550
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261550
**Head：** e2f75906e2fc34d0ea04df7461f1b2bb20a58f7c
**標題：** Redo SA-074 --run 已於 main 完整，QA 失敗歸因部署版本過舊
**開立：** task_pr.py 2026-12-17 03:51:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261550
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261550
**派交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261550.md
**退回原因:** QA 驗收 FAIL — `ommd --run --print "test"` 回 `error: unexpected argument '--run'`，exit 2（docs/acceptance/SA-074.md 條件 #1，AC-016-01）。
**調查結果:** `--run` 原始碼已完整 commit 至 main（c5fd89d7 實作、0536b3fe 縮減至模組化上限）；本分支此次僅補 Redo 調查筆記（docs/notes/swe/SA-074.md），未改動 `--run` 原始碼。
**根因:** QA 實測使用「已部署」`ommd @ 78bf1e5c`（0.6.0），該二進位檔早於 `--run` 實作 commit，故不認識 `--run`；非原始碼缺陷，而是部署版本過舊（deployment gap）。
**驗證:** `cargo check --workspace --tests` 通過；`module_lint` 無新違規（`interactive_loop` 266 ≤ 基準 277）；`cargo test --workspace --no-fail-fast` 73 通過、1 失敗（`import/tests.rs:87` codex TOML，預先存在缺陷，與 `--run` 無關）。
**AC-016-01:** 原始碼邏輯正確（`--run --print "test"` 印初始提示 `test`，輸入 `exit` 優雅結束並回 0），待 platform 以較新 commit 重新部署後 QA 重測即可通過。
**AC-016-02:** 未提供 `--run` 時維持單一指令行為，正常。
**結論:** source 已完整，QA 阻斷點在於部署版本，由 platform 重新部署或 PM/Lead 判定 Deployed；不另開 source 修正 PR。
