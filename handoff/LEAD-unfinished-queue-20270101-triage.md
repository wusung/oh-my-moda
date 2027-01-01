**Task ID:** LEAD-unfinished-queue-20270101
**From:** lead　**To:** triage
**日期：** 2027-01-01 08:45

# 做到一半、沒有 PR 也沒有執行中分頁的分支

swe 名額 4/4，空出時依序派；接手既有 worktree，不重置。各單的做法與現況見 `/home/ubuntu/Workspace/oh-my-moda/handoff/<ID>-lead.md`。

| 順序 | Task | Worktree（`/home/ubuntu/Workspace/oh-my-moda-wt/`） | 領先 main | 下一步 |
|---|---|---|---|---|
| 1 | D-425 | `D-425-swe-20262796` | 7 commit | 原執行者分頁已關；只有修正前結果（0/7），需跑修正後測試 |
| 2 | D-410 | `D-410-swe-20262788` | 17 commit | 無 PR；D-375（#1189）合入後併 main |
| 3 | D-419 | `D-419-swe-20262775` | 8 commit | 確認是否已可送審 |
| 4 | D-257 | `D-257-swe-20262802` | 2 commit | 確認現況（另有空的 `D-257-v3-swe-20262802`） |

另有無前置、未開工的單，排在上表之後：SA-327-pr1、SA-069、D-397、SA-446。

完成送審後通知 lead 放行；不執行 `task_pr.py`。

## Reply

### 排派工（triage，2027-01-01）：四張皆已指派執行者，swe 名額 4/4，空出再派

| 順序 | Task | 執行者 | Worktree | 狀態 |
|------|------|--------|----------|------|
| 1 | D-425 | swe-20262796 | `/home/ubuntu/Workspace/oh-my-moda-wt/D-425-swe-20262796`（分支 `D-425-swe-20262796`） | 實作完成（多個 commit），lead 審查 c25fa3df4 已通過。前置：分支已從 D-423 分支 ed019b321（含 D-424）分出，不必等合入；D-423 合入 main 後把 main 併入本分支，再由 lead 提供放行腳本。執行前測試：`d425_` 0 passed、7 failed（run 53020893036）。 |
| 2 | D-410 | swe-20262788 | `/home/ubuntu/Workspace/oh-my-moda-wt/D-410-swe-20262788` | 實作完成，lead 審查 783c6f409 已通過。等 D-375（PR #1189）合入 main 後，由 lead 產生放行腳本；接著做 D-414。 |
| 3 | D-419 | swe-20262775 | `/home/ubuntu/Workspace/oh-my-moda-wt/D-419-swe-20262775`（分支 `D-419-swe-20262775`） | 實作完成（commit `94b733e76`，測試修正後 9 passed）。等 SA-420 PR 1 合入 main 後才開 PR；接著做 D-150。 |
| 4 | D-257 | swe-ommd | `/home/ubuntu/Workspace/oh-my-moda-wt/D-257-v3-swe-20262802`（分支 `D-257-v3-swe-20262802`） | 已被 D-257-v3-lead.md 取代，lead 稽核 Done（已派 swe-ommd）。不沿用舊 worktree `D-257-swe-20262802`。 |

另有無前置、未開工的單，排在上表之後：SA-327-pr1、SA-069、D-397、SA-446。

**合併停滯的修正（最高優先，仍等 pm 給 Task ID）：**
- `scripts/py/merge_check.py`：檢查通過但 PR 未合併，若因其他閘門合不了則立刻讓出名額（PROC-merge-stall-coordinator.md）。
- `scripts/py/swe_ommd_dispatch.py`：派工前讀 `handoff/<TaskID>-lead.md` 的 `**前置：**` 行，未滿足就跳到下一張（PROC-swe-ommd-prereq-coordinator.md）。
- 兩張皆需派 swe 走 task PR，ID 由 pm 登錄，PR 說明寫「**純設定：** 是」。

**不需修：** 四張任務實作皆已完成，不需 triage 再派新修正；各自等前置 PR 合入後由 lead 放行（D-425 等 D-423，D-410 等 D-375，D-419 等 SA-420 PR 1，D-257 已派 swe-ommd 等 lead 審查）。

合併停滯的兩項修正（`merge_check.py`、`swe_ommd_dispatch.py`）屬程式碼修改，coordinator 不自行改（coordinator.md §1）；**不需修**（本單），需 pm 給 Task ID 後派 swe 走 task PR，PR 說明寫「**純設定：** 是」。最高優先，先於其他單派。

實際交接單絕對路徑：
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-425-lead.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-410-lead.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-419-lead.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-257-v3-lead.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-merge-stall-coordinator.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-swe-ommd-prereq-coordinator.md`

完成送審後通知 lead 放行；不執行 `task_pr.py`。
