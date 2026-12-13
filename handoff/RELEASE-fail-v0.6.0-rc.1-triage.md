**Task ID:** RELEASE-v0.6.0-rc.1（卡出版：只擋 v0.6.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.6.0-rc.1（待正式線；基底 切點 main 95ff870（cut/v0.6.0，凍結線尚無 rc），切點 main 95ff870，分支 release/v0.6.0）失敗：revert SA-212（不屬本線）的 b60262b 在 release/v0.6.0 衝突（後來套用的修正依賴它）。主執行檔未變動（0.5.0）。本線任務：D-019 SA-060 SA-206 SA-248；cherry-pick：無；revert：SA-212。
**凍結：** v0.6.0 第一次切 release 分支即凍結（切點紀錄 /home/ubuntu/.local/state/oh-my-moda/release/cut/v0.6.0.txt）；重試 rc.1 從切點開始、只 cherry-pick 屬於本線的修正，不從 main 重切。切點之後合入 main 的新任務歸下一個版號（release.sh --lines 的 open=）。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.6.0`（從 切點 main 95ff870（cut/v0.6.0，凍結線尚無 rc） 建分支 <TaskID>-backport-v0.6.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.6.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.6.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.6.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.6.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.6.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.6.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.6.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.6.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
> Preparing worktree (new branch 'release/v0.6.0')
> HEAD is now at 95ff870c handoff: 自動提交 1 張交接單（pump 規則 11）
> On branch release/v0.6.0
> nothing to commit, working tree clean
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**判定：RELEASE-fail-v0.6.0-rc.1 出版阻斷（卡出版），優先處理（TRIAGE-procedure.md Step 0）。根因：release.sh 在 release/v0.6.0 上 revert SA-212（b60262b，不屬 v0.6.0 版本線）時發生衝突，後來套用的修正依賴 b60262b，導致 v0.6.0-rc.1 出版失敗。主執行檔未變動（0.5.0）。b60262b 已是 cut 切點 main 95ff870c 與 main 的祖先，release/v0.6.0 從切點切出後包含 b60262b 內容。**

**歸屬：SA-212（b60262b），出版修正範疇，屬 rel-triage 處理（RELEASE-fail）。**

**處置：依 exchange/scope 預設做法，從切點 main 95ff870c 建立 backport 分支：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh SA-212 0.6.0`，建 `SA-212-backport-v0.6.0` 與 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-212-backport-v0.6.0`；派 `rel-swe-<n>`（REL_CAP 2，不佔功能 swe 名額）在 worktree 做讓 release/v0.6.0 恢復的最小修正（解決 b60262b revert 衝突）並 commit，不寫合併單、不合併 main；完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal SA-212-backport-v0.6.0`；release.sh 下一輪合併此分支。同一修正再以 `RELEASE-v0.6.0-<slug>` 分支從 main forward-merge（`git cherry-pick -x` backport 分支的 commit），走一般批次，Task ID 欄寫 SA-212、分支欄寫 `RELEASE-v0.6.0-<slug>`。**

**同時請 PM 登錄 defect**（Source=defect，優先度最高（擋部署），依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.6.0-rc.1-triage.md`）；僅同步登錄，不等 PM。`herdr agent prompt wD:pW "請登錄 defect：SA-212、release/v0.6.0 revert b60262b 衝突擋 v0.6.0-rc.1 出版，優先度最高（擋部署），依據 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.6.0-rc.1-triage.md"`**

swe 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-rel-swe-20261297.md`（rel-swe-20261297，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-212-backport-v0.6.0`，分支 `SA-212-backport-v0.6.0`）。swe commit 後由 lead 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal SA-212-backport-v0.6.0` 封存；release.sh 下一輪合併此分支；同一修正以 `RELEASE-v0.6.0-<slug>` forward-merge 到 main。

main 目前雜湊：`3dc5be89`；`wc -l AGENTS.md`：45。
