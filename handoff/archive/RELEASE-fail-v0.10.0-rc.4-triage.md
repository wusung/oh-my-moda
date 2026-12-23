**Task ID:** RELEASE-v0.10.0-rc.4（卡出版：只擋 v0.10.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.10.0-rc.4（待正式線；基底 v0.10.0-rc.3，切點 main ed81199，分支 release/v0.10.0）失敗：SA-210：cherry-pick 365d70e 到 release/v0.10.0 衝突（需要 backport 分支 SA-210-backport-v0.10.0，從 v0.10.0-rc.3 開）。主執行檔未變動（0.10.0-rc.3）。本線任務：D-065 D-070 D-079 D-083 D-084 D-085 D-088 D-092 D-094 D-095 D-096 D-100 D-105 SA-130 SA-210；cherry-pick：D-094 D-164 D-165 SA-210；revert：無。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.10.0`（從 v0.10.0-rc.3 建分支 <TaskID>-backport-v0.10.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.10.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.10.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.10.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.10.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.10.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.10.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.10.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.10.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
> Preparing worktree (resetting branch 'release/v0.10.0'; was at 210630c58)
> Updating files:  29% (1982/6739)Updating files:  30% (2022/6739)Updating files:  31% (2090/6739)Updating files:  32% (2157/6739)Updating files:  33% (2224/6739)Updating files:  34% (2292/6739)Updating files:  35% (2359/6739)Updating files:  36% (2427/6739)Updating files:  37% (2494/6739)Updating files:  38% (2561/6739)Updating files:  39% (2629/6739)Updating files:  40% (2696/6739)Updating files:  41% (2763/6739)Updating files:  42% (2831/6739)Updating files:  43% (2898/6739)Updating files:  44% (2966/6739)Updating files:  45% (3033/6739)Updating files:  46% (3100/6739)Updating files:  47% (3168/6739)Updating files:  48% (3235/6739)Updating files:  49% (3303/6739)Updating files:  50% (3370/6739)Updating files:  51% (3437/6739)Updating files:  52% (3505/6739)Updating files:  53% (3572/6739)Updating files:  54% (3640/6739)Updating files:  55% (3707/6739)Updating files:  56% (3774/6739)Updating files:  57% (3842/6739)Updating files:  58% (3909/6739)Updating files:  59% (3977/6739)Updating files:  60% (4044/6739)Updating files:  61% (4111/6739)Updating files:  62% (4179/6739)Updating files:  63% (4246/6739)Updating files:  64% (4313/6739)Updating files:  65% (4381/6739)Updating files:  66% (4448/6739)Updating files:  67% (4516/6739)Updating files:  68% (4583/6739)Updating files:  69% (4650/6739)Updating files:  69% (4662/6739)Updating files:  70% (4718/6739)Updating files:  71% (4785/6739)Updating files:  72% (4853/6739)Updating files:  73% (4920/6739)Updating files:  74% (4987/6739)Updating files:  75% (5055/6739)Updating files:  76% (5122/6739)Updating files:  77% (5190/6739)Updating files:  78% (5257/6739)Updating files:  79% (5324/6739)Updating files:  80% (5392/6739)Updating files:  81% (5459/6739)Updating files:  82% (5526/6739)Updating files:  83% (5594/6739)Updating files:  84% (5661/6739)Updating files:  85% (5729/6739)Updating files:  86% (5796/6739)Updating files:  87% (5863/6739)Updating files:  88% (5931/6739)Updating files:  88% (5973/6739)Updating files:  89% (5998/6739)Updating files:  90% (6066/6739)Updating files:  91% (6133/6739)Updating files:  92% (6200/6739)Updating files:  93% (6268/6739)Updating files:  94% (6335/6739)Updating files:  95% (6403/6739)Updating files:  96% (6470/6739)Updating files:  97% (6537/6739)Updating files:  98% (6605/6739)Updating files:  99% (6672/6739)Updating files: 100% (6739/6739)Updating files: 100% (6739/6739), done.
> HEAD is now at 210630c58 Merge pull request #621 from wusung/D-079-swe-20262228
> Auto-merging docs/usage.md
> Auto-merging oh-my-moda/crates/oh-my-moda-agent/src/agent.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-agent/src/lib.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar.rs
> CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar.rs
> CONFLICT (modify/delete): oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/progress.rs deleted in 365d70e4f (Merge pull request #653 from wusung/SA-210-swe-20262246) and modified in HEAD.  Version HEAD of oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/progress.rs left in tree.
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs
> CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/lib.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/turn_interrupt.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/tests/sa210_fixed_bar.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-config/src/lib.rs
> Auto-merging oh-my-moda/tests/acceptance/SA-210.sh
> CONFLICT (content): Merge conflict in oh-my-moda/tests/acceptance/SA-210.sh
> error: could not apply 365d70e4f... Merge pull request #653 from wusung/SA-210-swe-20262246
> hint: After resolving the conflicts, mark them with
> hint: "git add/rm <pathspec>", then run
> hint: "git cherry-pick --continue".
> hint: You can instead skip this commit with "git cherry-pick --skip".
> hint: To abort and get back to the state before "git cherry-pick",
> hint: run "git cherry-pick --abort".
> hint: Disable this message with "git config set advice.mergeConflict false"
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**不需修：** 這次停止是 rel-triage 與 PM 事先同意的結果，產品碼與兩項安全修正都沒有問題，不派 rel-swe。阻斷已由 PM 改出版計畫解除，推進器下一輪會重出 v0.10.0-rc.4。

- **根因：** 04:54 啟動出版後，#653（SA-210，`365d70e4fa60`）與 #635（D-094，`c8038656a`）才合入 main，這一輪因此挑到四項。#653 直接挑回 v0.10.0-rc.3 有 4 檔衝突，在推送前停止；沒有 tag、沒有部署，主執行檔仍是 v0.10.0-rc.3。
- **為什麼不封存 SA-210 的 backport 來消除衝突：** 那樣未在本線測過的 D-094 會跟著進 rc.4。
- **解除：** PM 已把兩個合併歸 v0.11.0（`52df75a2f`）。複核 `--plan-picks 0.10.0`：`picks=2 reverts=0`，只有 D-164、D-165 的 backport；`--dry-check`（不帶 `RELEASE_NOW`）為 `WOULD-RUN v0.10.0-rc.4`，不必再手動出版。
- **SA-210：** qa 已修好 `SA-210.sh` #5（`a01d181cf`），合併版與 main 都是 14 PASS、1 FAIL（#12 屬 SA-303）、1 SKIP。rc.4 部署後才由 PM 把 `365d70e4fa60` 改回 v0.10.0，並以 rc.4 為基底重開 backport；在那之前改回會再發生同樣的衝突。
- **依據：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-164-D-165-scratchpad-purge-rel-triage.md 、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-r2-backport-v0.10.0-rel-triage.md
- **驗證：** rc.4 部署後核對 hash、sha256、CI 與內容，結果寫在上述第一張單。

（release.sh 2026-12-23 05:43:38：v0.10.0-rc.4 出版 PASS，本單結案歸檔）
