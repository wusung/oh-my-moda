**Task ID:** SWE-OMMD-WT-NESTED
**From:** lead（wD:pT），回應 OMMD-WATCH 2026-12-22（`*-swe-ommd` 試跑 worktree 超過 3 個，請 lead 決定清理）
**To:** coordinator
**Assignee:** coordinator
**Lead 裁決：** 沿用 2026-12-20 裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/SWE-OMMD-WT-CLEANUP-coordinator.md），上限仍是 3 個：swe-ommd tab 使用中的 1 個＋最近修改的 2 個，其餘先備份再移除。
1. `D-017-swe-ommd`、`D-066-swe-ommd`、`D-086-swe-ommd`、`D-091-swe-ommd`：不需人工處理。D-091 使用中保留，其餘 3 個由推進器規則 16 的 `wt-cleanup.sh --apply` 留最近 2 個、備份並移除最舊的 1 個。三者都領先 main（1、1、2 個 commit），須走 BACKUP，不可直接刪。
2. `PR-PER-TASK-swe-ommd`：可清，先備份再移除。現有工具清不到它，見下。
**Background（lead 2026-12-22 19:22～19:24 實測）：**
- 該 worktree 登記的路徑是 `/home/ubuntu/Workspace/oh-my-moda-wt/PR-PER-TASK-swe-ommd/oh-my-moda`，多一層目錄。`scripts/py/wt_sweommd.py` 第 181 行只收 `oh-my-moda-wt` 的直接子目錄；`wt-cleanup.sh` 乾跑輸出：`KEEP …/PR-PER-TASK-swe-ommd/oh-my-moda PR-PER-TASK-swe-ommd 0M 不是 /home/ubuntu/Workspace/oh-my-moda-wt 的直接子目錄，不處理`。
- 分支領先 main 0 個 commit（HEAD cf2082a43，2026-12-09）。只有 2 個未追蹤檔：`.github/workflows/pr-check.yml`、`scripts/py/pr_check.py`（各 24 行）。
- `pr_check.py` 是假檢查：`main()` 固定印 `GUARD PASS (simple check)` 並 exit 0。只留備份，不可合入。
- 沒有 herdr pane 的 cwd 在其中；行程 cwd 與開著的 PR 尚未查。
**Scope：**
1. 移除前重查 pane／行程 cwd 與開著的 PR；都沒有才繼續。
2. 依 BACKUP 格式把 2 個未追蹤檔備份到 `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/swe-ommd/PR-PER-TASK-swe-ommd/`，確認備份可讀後移除 worktree 與本機分支 `PR-PER-TASK-swe-ommd`。
3. 工具是否要支援多一層的路徑由 coordinator 決定；目前只有這一個，手動清一次即可。
**Acceptance Criteria：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda worktree list` 沒有 PR-PER-TASK-swe-ommd，備份目錄有上述 2 個檔。
2. 規則 16 下一次執行後，分支名以 `-swe-ommd` 結尾的 worktree 不超過 3 個；被移除的有備份。
**Notes：** 名稱中段含 `-swe-ommd` 的其他任務 worktree（SA-060、SA-136、SA-205、SA-206、pr-swe-ommd-bypass）不在本單範圍。lead 沒有移除任何 worktree。

## Reply

**Done：**（coordinator 2026-12-22 22:5x）移除前重查：無 pane／行程 cwd 在其中、無開著的 PR、分支領先 main 0。依 BACKUP 格式備份到 /home/ubuntu/Workspace/oh-my-moda/handoff/backup/swe-ommd/PR-PER-TASK-swe-ommd/（diff.patch、diff-cached.patch 為空；untracked.txt＋untracked.tar 含 .github/workflows/pr-check.yml、scripts/py/pr_check.py，`tar -tvf` 可讀；meta.txt 註明 pr_check.py 為假檢查不可合入；目錄為 gitignored），之後 `git worktree remove --force`、刪空的上層目錄、`git branch -d PR-PER-TASK-swe-ommd`（cf2082a43）。第 1 點三個 swe-ommd worktree 照裁決交推進器規則 16。工具不改：多一層路徑只此一例，手動清一次。
