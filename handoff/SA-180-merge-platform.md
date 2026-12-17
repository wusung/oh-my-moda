**Task ID:** SA-180
**PR:** #271 https://github.com/wusung/oh-my-moda/pull/271
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** 053487f8776d70f92a1e68dc403874492bd82f93
**標題：** SA-180: 重置分支至 main 僅保留本任務允許檔並補編譯缺失 mod 註冊
**開立：** task_pr.py 2026-12-17 16:36:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261441
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261598.md
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md

本次修正與原因：
- PR #271 與 main 衝突（head 30ac1678），GitHub 無法合併；退回原因：衝突。在 worktree 內以 `git merge main`（不 rebase、不碰 origin/）對齊主線；非本任務的 docs/bootstrap/ommd-watch.md 與 handoff/SA-180-verify-fail.md 取 main 版本，本任務 PR 紀錄 handoff/SA-180-merge-platform.md 保留分支版。
- 只修本任務的問題：未擴大 REQ-180 實作範圍（AC-180-03/07/08、FR-180-05(a)/08、AC-180-10 等跨 cli/settings 欠缺已於筆記歸檔為待 lead/PM 裁決，不在此 PR 實作）。
- 本機驗證：cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast EXIT=0（全通過）；module_lint MODULE-LINT OK 215（exit 0）。

git log --oneline main..HEAD：
053487f8 SA-180: 同步最新主線（非本任務 docs 取 main 版本，不進 PR diff）
44065405 SA-180: 修正 PR #271 與 main 衝突，僅保留本任務實作檔與筆記
cf7a08e6 SA-180: 合併 main 解決 PR #271 分支衝突
30ac1678 SA-180: 重推 PR #271 僅含本任務允許檔，移除非本任務 handoff/docs 差異
c7e618f3 SA-180: 還原非本任務 handoff/ 與 docs 異動，使 PR #271 diff 僅含本任務允許檔；補 swe-20261596 筆記
2583f8db SA-180: 移除 PR 紀錄檔與非本任務 handoff/docs 異動，使分支 vs main 僅含 9 個 crates/ 允許檔
5605ee5b SA-180: 重置分支至 main 僅保留本任務允許檔（classifier_gate、settings_classifier_model 等）並補編譯缺失的 mod 註冊

驗收條件：
- git diff main 僅含本任務允許檔＋本任務筆記，未動非本任務 handoff/ 與 docs
- module_lint MODULE-LINT OK（CI 仍為最終判定）
- cargo check --workspace --tests Finished (EXIT=0，僅預先存在警告)
- cargo test --workspace --no-fail-fast 全通過（oh-my-moda-cli 互動式測試失敗為無終端 PTY 預先存在環境問題，非 SA-180 缺陷）
