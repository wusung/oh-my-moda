**Task ID:** SA-180
**PR:** #270 https://github.com/wusung/oh-my-moda/pull/270
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** b218865ae7e5867923475a6fc5468634229f94d6
**標題：** SA-180: 修正 PR #250 退回，歸還分支 diff 僅含本任務允許檔
**開立：** task_pr.py 2026-12-17 15:04:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261595.md（本輪）
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md（CI lint FAIL run 49981183169 job=lint；head dd613155；多筆 merge-guard「task PR 不得改 handoff/」；review agent「PR diff 夾雜非本任務異動」）

本次修正與原因：
- PR #250 連續被擋，末項為 CI lint FAIL（run 49981183169，job=lint）。本機 re-run module_lint 根因：scripts/module-baseline.json 把 interactive.rs::interactive_loop 基準由 main 的 277 下修為 266，該函式實際 270 行且未於本任務異動內（interactive.rs 與 main 相同），產生新違規；已於 97ad032e 復原 baseline 為 277，本機 module_lint MODULE-LINT OK。
- 多筆 merge-guard「task PR 不得改 handoff/」與 review agent「PR diff 夾雜非本任務異動」：以 `git checkout main -- <檔>` 將分支殘留的非本任務檔還原為 main 版本（docs/bootstrap/ommd-watch.md、handoff/SA-180-round-limit-lead.md、handoff/SA-180-swe-20261594.md、handoff/SA-180-verify-fail.md、handoff/PR-250-review.md），使 PR diff 乾淨。
- 以 `git merge main` 對齊主線（不 rebase、不碰 origin/）。
- docs/notes/swe/SA-180.md：補 2026-12-17 swe-20261595 筆記（結果／根因／教訓，僅寫事實）。

本次 commit 未擴大實作（7 個允許檔內 FR-180-06／07、AC-180-08 缺陷已於 dd613155 完成並本機通過）；其餘 REQ-180 欄位（--debug-file、/status、--help、CLAUDE_CODE_AUTO_MODE_MODEL env、denyInsteadOfPrompting）需動 cli/settings，與「PR diff 僅含本任務 7 個實作檔」衝突，故不實作，改列為待 lead／PM 裁決。

git log --oneline main..HEAD：
b218865a SA-180: 再還原 main 新進入的非本任務 handoff/docs 檔，使 PR diff 僅含本任務允許檔
60575f49 SA-180: 還原分支殘留非本任務 handoff/docs 檔，使 PR diff 僅含本任務允許檔；補 2026-12-17 swe-20261595 筆記

改了哪些檔與原因：
- handoff/SA-180-merge-platform.md：本任務 PR 紀錄（腳本寫入）
- oh-my-moda/docs/notes/swe/SA-180.md：補 swe-20261595 筆記
- docs/bootstrap/ommd-watch.md、handoff/PR-250-review.md、handoff/SA-180-swe-20261595.md、handoff/SA-180-round-limit-lead.md、handoff/SA-180-swe-20261594.md、handoff/SA-180-verify-fail.md：已還原為 main 版本，移出 PR diff

驗收條件：
- `git diff <merge-base>` 僅含 7 個 SA-180 實作檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs）＋docs/notes/swe/SA-180.md＋scripts/module-baseline.json 與本任務 PR 紀錄 handoff/SA-180-merge-platform.md，未動非本任務 handoff/ 與 docs。
- module_lint MODULE-LINT OK（本機；CI 仍為最終判定）。
- cargo check --workspace --tests Finished（oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent classifier 10/10 通過（164 passed, 0 failed）；其餘 crate 全過；oh-my-moda-cli sa201 互動式測試失敗為無終端 PTY 時序，預先存在環境問題，非 SA-180 缺陷。
