**Task ID:** RELEASE-v0.9.0-rc.5（卡出版：只擋 v0.9.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.9.0-rc.5（待正式線；基底 v0.9.0-rc.4，切點 main 69ad4f6，分支 release/v0.9.0）失敗：revert SA-210（計畫排除）的 062ce2d 在 release/v0.9.0 衝突（後來套用的修正依賴它）；可由 backport 取代：backport-register.sh 062ce2df112a 0.9.0，swe 在分支上 git revert -m 1 062ce2df112a 解衝突後 --seal。主執行檔未變動（0.9.0-rc.4）。本線任務：CC-ALLTOOLS D-008 D-009 D-021 D-025-swe-ommd-handoff-execution-defect D-030 D-031 D-039 D-043 D-044 D-045 D-050 D-052 D-053 D-063 D-066 D-071 D-076 D-082 MAIN-CI-fail-cd682be20296 OMMD-UTF8-ERROR REBRAND-oh-my-jet-1 SA-013 SA-043 SA-060-swe-ommd-handoff-location-defect SA-060-swe-ommd-verify-fail SA-064 SA-067 SA-121 SA-122 SA-124 SA-133 SA-134 SA-142 SA-206-swe-ommd-task-mismatch-defect SA-209-swe-ommd-edit-failure-defect SA-249 SA-251 SA-252 SA-253 SA-254 SA-261 SA-267 SA-294 SEC-ommd-env；cherry-pick：D-060 D-082 SA-100 SA-102 SA-110 SA-111；revert：SA-210。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.9.0`（從 v0.9.0-rc.4 建分支 <TaskID>-backport-v0.9.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.9.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.9.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.9.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.9.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.9.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.9.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.9.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.9.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
> Preparing worktree (resetting branch 'release/v0.9.0'; was at 05f4f5c8d)
> HEAD is now at 05f4f5c8d Merge pull request #502 from wusung/SA-043-swe-20261981
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs
> CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/render.rs
> CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-cli/src/render.rs
> error: could not revert 062ce2df1... Merge pull request #219 from wusung/SA-210-swe-20261510
> hint: After resolving the conflicts, mark them with
> hint: "git add/rm <pathspec>", then run
> hint: "git revert --continue".
> hint: You can instead skip this commit with "git revert --skip".
> hint: To abort and get back to the state before "git revert",
> hint: run "git revert --abort".
> hint: Disable this message with "git config set advice.mergeConflict false"
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**裁決：** 採用 TRIAGE-procedure §12 (a) 方案，在 release/v0.9.0 線上回滾肇事任務 SA-210（commit `062ce2df112a`），再 forward-merge 到 main。

**根因：** `release/v0.9.0`（HEAD `05f4f5c8d`）上 `git revert 062ce2d`（SA-210，PR #219，修改 `interactive.rs` +70、`render.rs` +48）發生內容衝突（兩檔皆 CONFLICT），導致 `v0.9.0-rc.5` 出版失敗，主執行檔仍停在 rc.4。SA-210 擁有這兩個檔的改動，歸屬 SA-210。

**修正分支：** `SA-210-backport-v0.9.0`，基底 `v0.9.0-rc.4`（release/v0.9.0 切點），由 rel-swe 執行 `git revert -m 1 062ce2df112a` 並解衝突，commit 後 `backport-register.sh --seal SA-210-backport-v0.9.0`。

**同步 forward-merge 到 main：** rel-swe 完成 backport commit 後，從 main 開 `RELEASE-v0.9.0-sa210-revert`、`git cherry-pick -x` backport 的 commit，寫合併單（Task ID 欄＝SA-210）走一般批次 forward-merge 到 main。

**派給：** rel-swe-20262094（已完成）。

**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-backport-v0.9.0-rel-swe-20262094.md`（Reply 已寫結果）

**結果：** rel-swe 已完成 `git revert -m 1 062ce2df112a` 並 commit（`38fca2100` "Revert 'Merge pull request #219 from wusung/SA-210-swe-20261510'"），worktree 乾淨。`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 與主線一致（auth×3、plugin install×1 為環境/主線既有紅燈，非本任務回歸）。已由 rel-triage 執行 `backport-register.sh --seal SA-210-backport-v0.9.0` → `BACKPORT OK SA-210-backport-v0.9.0 38fca2100211`。

**下一步（待執行）：** 從 main 開 `RELEASE-v0.9.0-sa210-revert`、`git cherry-pick -x 38fca2100`，走一般批次 forward-merge 到 main；release.sh 下一輪合併 SA-210-backport-v0.9.0，v0.9.0-rc.5 出版即可恢復。
