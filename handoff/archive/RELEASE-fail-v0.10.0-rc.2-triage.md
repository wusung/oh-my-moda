**Task ID:** RELEASE-v0.10.0-rc.2（卡出版：只擋 v0.10.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.10.0-rc.2（待正式線；基底 v0.10.0-rc.1，切點 main ed81199，分支 release/v0.10.0）失敗：backport 分支不合規：SA-043-backport-v0.10.0 不是從目前基底 v0.10.0-rc.1（bc8989d）開出（基底已改變，例：rc.1 成功後切點→rc.1；請從新基底重開並 --seal）；。主執行檔未變動（0.10.0-rc.1）。本線任務：D-065 D-070 D-079 D-083 D-084 D-085 D-086 D-088 D-092 D-094 D-095 D-096 D-100 D-105 SA-130 SA-210；cherry-pick：無；revert：無。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.10.0`（從 v0.10.0-rc.1 建分支 <TaskID>-backport-v0.10.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.10.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.10.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.10.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.10.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.10.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.10.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.10.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.10.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

### rel-triage（2026-12-22 21:56）：過期登記造成，不派 rel-swe；等撤銷封存

- **根因：** `SA-043-backport-v0.10.0`（527232d2e）從切點 ed81199 開出並已封存，rc.1 沒有採用。rc.1 成功後基底換成 bc8989d，release.sh 判為不合規而停止。不是產品缺陷。
- **不需要重做這個 backport：** 分支改動的 3 個檔（auth/tests.rs、auth_status.rs、sa043_permission_prompts.rs）與 v0.10.0-rc.1 `git diff` 為空，內容已在本線。
- **影響：** `--plan-picks 0.10.0` 為 picks=0、reverts=0，目前沒有等待出版的內容，所以現在沒有延誤。D-125、D-128 合入 main 後就會被擋，須在那之前解除。
- **處置：** 與 SA-210（v0.8.0、v0.9.0）同類，一併交 coordinator 撤銷封存：/home/ubuntu/Workspace/oh-my-moda/handoff/BACKPORT-stale-SA-210-coordinator.md。不建議照自動訊息「從新基底重開並 seal」，那會是空的 backport。
- **結案條件：** `--plan-picks 0.10.0` 沒有 BACKPORT-REJECT。
- **另一件事（不擋出版）：** d52280adc 對 auth/tests.rs、auth_status.rs 的測試修正，main 還沒有。原單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-backport-v0.10.0-rel-swe-20262182.md 尚未完成。

（release.sh 2026-12-22 23:37:43：v0.10.0-rc.2 出版 PASS，本單結案歸檔）
