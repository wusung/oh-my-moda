**Task ID:** SA-180
**PR:** #302 https://github.com/wusung/oh-my-moda/pull/302
**分支：** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**Head：** 41803dec90d5e795f5f8926f98fcb31eb337bcf0
**標題：** SA-180: 修正權限閘門設定鍵為 permissions.denyInsteadOfPrompting（REQ-128）
**開立：** task_pr.py 2026-12-18 09:57:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-180
**分支:** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261682.md
**原 verify-fail:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md

**git log --oneline main..HEAD:**
41803dec9 SA-180: 再次對齊目前 main（e89104a47），確保 PR diff 僅含本任務 REQ-128 權限閘門變更
83759e309 SA-180: 解決 PR #302 與 main 衝突，PR diff 僅含本任務 REQ-128 權限閘門變更
187d85e81 SA-180: 還原非本任務 handoff 與 docs 檔至 main 版本
e4e56a0d1 SA-180: 還原非本任務 acceptance 檔至 main 版本
005519df9 Merge branch 'main' into SA-180-swe-20261669
6003c9e40 SA-180: 修正權限閘門設定鍵為 permissions.denyInsteadOfPrompting（REQ-128）
c1e4828e3 Merge branch 'main' into SA-180-swe-20261669
eb279eaa6 SA-180: 修復 PR #300 與 main 衝突，僅保留本任務變更

**本次修正與原因：**
PR #302（head 187d85e81）退回：與 main 衝突，GitHub 無法合併（SA-180-verify-fail.md 末條）。本輪以 `git merge main` 對齊主線（不 rebase、不碰 origin/），並將非本任務的 handoff/、docs/、qa/、auth/ 異動還原為 main 版本；`git diff main --stat` 僅剩本任務 SA-180 權限閘門變更（5 檔）與本任務 PR 紀錄。REQ-128 `permissions.denyInsteadOfPrompting` 實作（設定鍵、loop_.rs 接線、非布林 fail-closed、5 單元測試）已在 tree，並本機通過 cargo check／cargo test／module_lint。

**驗收條件：** REQ-128 FR-128-01／AC-128-01（Manual + denyInsteadOfPrompting: true，寫檔不出現互動提示、該呼叫未執行、回合繼續且模型收到拒絕結果）、AC-128-03（未設定維持現行提示路徑）、AC-128-05（非布林值載入階段報錯）、FR-128-05/06（明確 deny 規則優先、不提升權限）。
