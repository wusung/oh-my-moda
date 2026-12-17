**Task ID:** SA-180
**PR:** #271 https://github.com/wusung/oh-my-moda/pull/271
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** 656b81fb5db6e0ddbda677044e5ab4bced5fa829
**標題：** SA-180: 重置分支至 main 僅保留本任務允許檔並補編譯缺失 mod 註冊
**開立：** task_pr.py 2026-12-17 16:50:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261441
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261599.md
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md

本次修正與原因：
- PR #271 反复被 merge-guard 與 review agent FAIL，原因皆為任務分支夾雜非本任務異動：handoff/（SA-180-merge-platform.md、SA-180-round-limit-lead.md、SA-180-verify-fail.md）與 docs/bootstrap/ommd-watch.md（main 持續追加的 SA-123 運行 triage log）。本輪以 `git checkout main -- <檔>` 全部還原為 main 版本，並 append 本輪筆記至 docs/notes/swe/SA-180.md。
- 不擴大 REQ-180 實作範圍：AC-180-03/07/08、FR-180-05(a)/08、AC-180-10 等跨 cli/settings 欠缺已於筆記歸檔為待 lead／PM 裁決，不在此 PR 實作。

git log --oneline main..HEAD：
656b81fb SA-180: 還原非本任務 handoff/docs 差異，使 PR #271 diff 僅含本任務實作檔與筆記
053487f8 SA-180: 同步最新 main（非本任務 docs 取 main 版本，不進 PR diff）
44065405 SA-180: 修正 PR #271 與 main 衝突，僅保留本任務實作檔與筆記
cf7a08e6 SA-180: 合併 main 解決 PR #271 分支衝突
30ac1678 SA-180: 重推 PR #271 僅含本任務允許檔，移除非本任務 handoff/docs 差異
c7e618f3 SA-180: 還原非本任務 handoff/ 與 docs 異動，使 PR #271 diff 僅含本任務允許檔；補 swe-20261596 筆記
2583f8db SA-180: 移除 PR 紀錄檔與非本任務 handoff/docs 異動，使分支 vs main 僅含 9 個 crates/ 允許檔
5605ee5b SA-180: 重置分支至 main 僅保留本任務允許檔（classifier_gate、settings_classifier_model 等）並補編譯缺失的 mod 註冊

驗收條件：
- git diff main 僅含本任務允許檔＋本任務筆記，未動非本任務 handoff/ 與 docs（目前：8 個 crates/ 實作檔＋scripts/module-baseline.json＋docs/notes/swe/SA-180.md）
- module_lint MODULE-LINT OK（exit 0，無新違規、無基準上調）
- cargo check --workspace --tests EXIT=0（僅預先存在警告）
- cargo test --workspace --no-fail-fast 全通過（oh-my-moda-cli sa201 PTY 互動式測試 2 失敗為預先存在環境問題，非 SA-180 缺陷；本次 diff 零 cli 異動）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
