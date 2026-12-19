**Task ID:** RELEASE-v0.8.0-rc.5（卡出版：只擋 v0.8.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.8.0-rc.5（待正式線；基底 v0.8.0-rc.4，切點 main 710ece3，分支 release/v0.8.0）失敗：SA-090：cherry-pick a01aaa8 到 release/v0.8.0 衝突（需要 backport 分支 SA-090-backport-v0.8.0，從 v0.8.0-rc.4 開）。主執行檔未變動（0.8.0-rc.4）。本線任務：D-004 D-020 D-022 D-025 D-026 D-027 D-028 D-032 D-033 SA-008 SA-048 SA-058 SA-060 SA-065 SA-066 SA-070 SA-073 SA-074 SA-076 SA-078 SA-079 SA-081 SA-082 SA-083 SA-084 SA-085 SA-086 SA-087 SA-088 SA-089 SA-090 SA-091 SA-092 SA-093 SA-094 SA-095 SA-096 SA-097 SA-098 SA-099 SA-100 SA-101 SA-102 SA-103 SA-104 SA-105 SA-107 SA-110 SA-111 SA-113 SA-117 SA-118 SA-172 SA-173 SA-175 SA-176 SA-180 SA-197 SA-201 SA-211 SA-213 SA-214 SA-215 SA-216 SA-217 SA-220 SA-221 SA-238 SA-242 SA-245 SA-250 SA-255 SA-258 SA-271 SA-272 SA-273；cherry-pick：D-032 D-033 SA-090 SA-273；revert：無。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.8.0`（從 v0.8.0-rc.4 建分支 <TaskID>-backport-v0.8.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.8.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.8.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.8.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.8.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.8.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.8.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.8.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.8.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
> Preparing worktree (resetting branch 'release/v0.8.0'; was at ad6ab4dfb)
> Updating files:  52% (2630/5032)Updating files:  53% (2667/5032)Updating files:  54% (2718/5032)Updating files:  55% (2768/5032)Updating files:  56% (2818/5032)Updating files:  57% (2869/5032)Updating files:  58% (2919/5032)Updating files:  59% (2969/5032)Updating files:  60% (3020/5032)Updating files:  61% (3070/5032)Updating files:  62% (3120/5032)Updating files:  63% (3171/5032)Updating files:  64% (3221/5032)Updating files:  65% (3271/5032)Updating files:  66% (3322/5032)Updating files:  67% (3372/5032)Updating files:  68% (3422/5032)Updating files:  69% (3473/5032)Updating files:  70% (3523/5032)Updating files:  71% (3573/5032)Updating files:  72% (3624/5032)Updating files:  73% (3674/5032)Updating files:  74% (3724/5032)Updating files:  75% (3774/5032)Updating files:  76% (3825/5032)Updating files:  77% (3875/5032)Updating files:  78% (3925/5032)Updating files:  79% (3976/5032)Updating files:  80% (4026/5032)Updating files:  81% (4076/5032)Updating files:  82% (4127/5032)Updating files:  83% (4177/5032)Updating files:  84% (4227/5032)Updating files:  85% (4278/5032)Updating files:  86% (4328/5032)Updating files:  87% (4378/5032)Updating files:  88% (4429/5032)Updating files:  89% (4479/5032)Updating files:  90% (4529/5032)Updating files:  91% (4580/5032)Updating files:  92% (4630/5032)Updating files:  93% (4680/5032)Updating files:  94% (4731/5032)Updating files:  95% (4781/5032)Updating files:  96% (4831/5032)Updating files:  96% (4871/5032)Updating files:  97% (4882/5032)Updating files:  98% (4932/5032)Updating files:  99% (4982/5032)Updating files: 100% (5032/5032)Updating files: 100% (5032/5032), done.
> HEAD is now at ad6ab4dfb Merge pull request #425 from wusung/SA-008-swe-20261887
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/args.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/setup.rs
> [release/v0.8.0 b7d4df5ca] Merge pull request #427 from wusung/D-032-swe-20261888
>  Author: Wusung Peng <twkoci@gmail.com>
>  Date: Sun Dec 20 05:08:38 2026 +0800
>  5 files changed, 127 insertions(+), 42 deletions(-)
> Auto-merging scripts/module-baseline.json
> [release/v0.8.0 13aeb4b33] Merge pull request #428 from wusung/D-033-swe-20261889
>  Author: Wusung Peng <twkoci@gmail.com>
>  Date: Sun Dec 20 05:27:52 2026 +0800
>  5 files changed, 283 insertions(+), 10 deletions(-)
>  create mode 100644 oh-my-moda/crates/oh-my-moda-model/src/client_timeouts.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-model/tests/d033_client_timeouts.rs
> Auto-merging docs/notes/swe/SA-090.md
> CONFLICT (content): Merge conflict in docs/notes/swe/SA-090.md
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs
> Auto-merging oh-my-moda/tests/acceptance/SA-090.sh
> CONFLICT (content): Merge conflict in oh-my-moda/tests/acceptance/SA-090.sh
> error: could not apply a01aaa8df... Merge pull request #429 from wusung/SA-090-swe-20261890
> hint: After resolving the conflicts, mark them with
> hint: "git add/rm <pathspec>", then run
> hint: "git cherry-pick --continue".
> hint: You can instead skip this commit with "git cherry-pick --skip".
> hint: To abort and get back to the state before "git cherry-pick",
> hint: run "git cherry-pick --abort".
> hint: Disable this message with "git config set advice.mergeConflict false"
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**裁決（triage，2026-12-20）：** 在本線修（Scope 1），已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-backport-v0.8.0-swe-20261908.md（swe-20261908，wD:p268）。不排除 SA-090、不放棄本線。

- 根因：只有非程式碼檔衝突（`docs/notes/swe/SA-090.md`、`oh-my-moda/tests/acceptance/SA-090.sh`）。main 上另有兩個非合併 commit 改過這兩個檔而沒進本線：`dfcb72f7d`（2026-12-19 SA-090 筆記，純文件）、`854b89776`（2026-12-20 qa 驗收腳本）。`release-plan.sh --include` 只接受合併 sha，無法把它們納入，所以走 backport。程式碼（`commands/default.rs` 等）自動合併成功。
- 解法：`backport-register.sh SA-090 0.8.0` → `BACKPORT OK SA-090-backport-v0.8.0 v0.8.0-rc.4`（基底 ad6ab4dfb）。swe 在該 worktree `cherry-pick -x -m 1 a01aaa8df`，兩個衝突檔取 PR #429 合入後的版本（`git diff a01aaa8df main` 兩檔無差異，等於 main 現況），跑 cargo check 與 SA-090 相關測試後 commit。
- 不需 forward-merge：main 已含 a01aaa8df。
- 後續：swe 完工後由 triage 執行 `backport-register.sh --seal SA-090-backport-v0.8.0`，再以 `release.sh --plan-picks 0.8.0` 確認。

**封存完成（triage，06:15）：** swe-20261908 commit `cc2f88216`（SA-090 自身檔案與 a01aaa8df 無差異；cargo check 通過，sa090_setup_token 6 passed／setup_token 單元 9 passed，0 failed）。`backport-register.sh --seal SA-090-backport-v0.8.0` → `BACKPORT OK SA-090-backport-v0.8.0 cc2f882160ae`。`release.sh --plan-picks 0.8.0` → `MERGE SA-090-backport-v0.8.0@cc2f882 SA-090｜backport，取代 a01aaa8`、`PLAN-PICKS v0.8.0 picks=4 reverts=0 skipped=26`；`release.sh --dry-check` → `RELEASE WOULD-RUN v0.8.0-rc.5 main 4b4268a87`。
