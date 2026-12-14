**Task ID:** TASKPR-SA-250-changelog-2.1.347-pr-fail
**From:** pr-merge.sh（自動產生）
**To:** triage（wD:pF8）
**Background:** 任務分支 `SA-250-changelog-2.1.347` 經 PR 合入連續 3 次失敗：PR #149 已合入 GitHub（2e33a1e43ed0），本機 main 同步失敗：主 working tree 未提交改動擋住本機 main 同步（error: The following untracked working tree files would be overwritten by merge: oh-my-moda/docs/requirements/sa/REQ-250-eval-builder.md oh-my-moda/docs/requirements/sa/REQ-251-account-org-continuatio）：請 triage 清理。
**Steps:**
1. Bash `tail -40 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/patrol.log | grep '\[pr\]'` 與 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-merge.sh --status SA-250-changelog-2.1.347`，貼真實輸出。
2. 查明原因（gh 登入、網路、GitHub 分支保護、合併衝突）；排除後由推進器重跑（不要自行 gh pr merge／create）。
3. 結論寫在本單 Reply。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** PR #149 (SA-250-changelog-2.1.347) 已合入 GitHub (2e33a1e4)，PR 合入本身成功。導致本機 main 同步失敗的直接原因是主 working tree 的 untracked files (`oh-my-moda/docs/requirements/sa/REQ-250-eval-builder.md`、`oh-my-moda/docs/requirements/sa/REQ-251-account-org-continuation-prompt.md`) would be overwritten by merge；這兩個檔案已不存在於 working tree，merge 障礙已清除，非 gh 登入／網路／GitHub 分支保護／合併衝突問題。本機 main 仍落後 origin/main（GitHub 實際已含 PR #149 的 2e33a1e4），需由推進器重跑 `main_sync.py` 同步本機 main（不要自行 gh pr merge／create）。此為技術做法／檔案處置，由 triage 自行裁決（決策權同 lead），不上報使用者（不涉及權限、破壞性不可逆操作、碰遠端、資源上限或合約成本）。
**派給誰:** 推進器（scripts/py/main_sync.py，每 180 秒自動重試；或手動執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda`）
**不需修:** 否（本機 main 仍需同步 origin/main；但 untracked files 障礙已清除，可由推進器重跑）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/TASKPR-SA-250-changelog-2.1.347-pr-fail-triage.md
**預計驗證方式:**
- 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-merge.sh --status SA-250-changelog-2.1.347` 顯示 `PR MERGED #149` 且本機 main 與 origin/main 一致
- 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`
- 確認 PR #149 的變更（changelog 吸收 SA-256~265）已反映在本機 main
