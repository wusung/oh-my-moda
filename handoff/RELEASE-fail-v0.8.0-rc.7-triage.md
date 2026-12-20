**Task ID:** RELEASE-v0.8.0-rc.7（卡出版：只擋 v0.8.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.8.0-rc.7（待正式線；基底 v0.8.0-rc.6，切點 main 710ece3，分支 release/v0.8.0）失敗：SA-196：cherry-pick 3bbd078 到 release/v0.8.0 衝突（需要 backport 分支 SA-196-backport-v0.8.0，從 v0.8.0-rc.6 開）。主執行檔未變動（0.8.0-rc.6）。本線任務：D-004 D-020 D-022 D-025 D-026 D-027 D-028 D-032 D-033 D-034 D-035 D-036 D-037 D-038 D-040 SA-008 SA-048 SA-058 SA-060 SA-065 SA-066 SA-070 SA-073 SA-074 SA-076 SA-078 SA-079 SA-081 SA-082 SA-083 SA-084 SA-085 SA-086 SA-087 SA-088 SA-089 SA-090 SA-091 SA-092 SA-093 SA-094 SA-095 SA-096 SA-097 SA-098 SA-099 SA-100 SA-101 SA-102 SA-103 SA-104 SA-105 SA-107 SA-110 SA-111 SA-113 SA-117 SA-118 SA-172 SA-173 SA-175 SA-176 SA-180 SA-196 SA-197 SA-201 SA-211 SA-213 SA-214 SA-215 SA-216 SA-217 SA-220 SA-221 SA-238 SA-242 SA-245 SA-250 SA-255 SA-258 SA-271 SA-272 SA-273；cherry-pick：D-034 D-035 D-038 D-040 SA-060 SA-176 SA-196；revert：無。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.8.0`（從 v0.8.0-rc.6 建分支 <TaskID>-backport-v0.8.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.8.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.8.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.8.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.8.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.8.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.8.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.8.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.8.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
> Preparing worktree (resetting branch 'release/v0.8.0'; was at c01e74c31)
> HEAD is now at c01e74c31 Merge pull request #438 from wusung/D-037-swe-20261900
> Auto-merging oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs
> [release/v0.8.0 a763fc942] Merge pull request #430 from wusung/D-035-swe-20261892
>  Author: Wusung Peng <twkoci@gmail.com>
>  Date: Sun Dec 20 05:45:46 2026 +0800
>  2 files changed, 169 insertions(+), 13 deletions(-)
>  create mode 100644 oh-my-moda/crates/oh-my-moda-agent/tests/tool_result_is_error_test.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/args.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/setup.rs
> [release/v0.8.0 b94a89577] Merge pull request #439 from wusung/D-034-swe-20261901
>  Author: Wusung Peng <twkoci@gmail.com>
>  Date: Sun Dec 20 07:36:01 2026 +0800
>  5 files changed, 119 insertions(+), 17 deletions(-)
> Auto-merging docs/usage.md
> Auto-merging oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs
> CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-agent/src/loop_/tests.rs
> Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/args.rs
> CONFLICT (modify/delete): oh-my-moda/tests/acceptance/SA-196.sh deleted in HEAD and modified in 3bbd0781e (Merge pull request #440 from wusung/SA-196-swe-20261899).  Version 3bbd0781e (Merge pull request #440 from wusung/SA-196-swe-20261899) of oh-my-moda/tests/acceptance/SA-196.sh left in tree.
> Auto-merging scripts/module-baseline.json
> CONFLICT (content): Merge conflict in scripts/module-baseline.json
> error: could not apply 3bbd0781e... Merge pull request #440 from wusung/SA-196-swe-20261899
> hint: After resolving the conflicts, mark them with
> hint: "git add/rm <pathspec>", then run
> hint: "git cherry-pick --continue".
> hint: You can instead skip this commit with "git cherry-pick --skip".
> hint: To abort and get back to the state before "git cherry-pick",
> hint: run "git cherry-pick --abort".
> hint: Disable this message with "git config set advice.mergeConflict false"
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**裁決（triage，2026-12-20）：** 在本線修（Scope 1），已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-196-backport-v0.8.0-swe-20261933.md（swe-20261933，wD:p27X）。不排除 SA-196。

- 根因（以拋棄式 worktree 從 v0.8.0-rc.6 模擬 `cherry-pick -m 1 3bbd0781e`，模擬後已移除）：
  1. `loop_.rs` 只有一處衝突，在 `mod` 宣告區：PR 端除了 SA-196 的 `mod max_turns;`、`pub use max_turns::{…}`、`use max_turns::LimitSource;`，還帶了 main 上 `mod d009_manual_reason;`（D-009）與 `mod safety_gate;`（SA-254）。這兩個模組不屬本線，rc.6 沒有對應的檔，自動合併後的 loop_.rs 也沒有引用它們。
  2. `tests/acceptance/SA-196.sh` 本線不存在（modify/delete）。
  3. `scripts/module-baseline.json`。
- 解法：`backport-register.sh SA-196 0.8.0` → `BACKPORT OK SA-196-backport-v0.8.0 v0.8.0-rc.6`。swe 只加入 max_turns 的三行，不帶 d009／safety_gate；驗收腳本取 PR 版本；baseline 取本線版本（不碰 scripts/）。之後跑 cargo check、max_turns 測試與 module_lint。
- 不需 forward-merge：main 已含 3bbd0781e。完工後 triage `--seal` 並以 plan-picks／dry-check 確認。
- 備註：swe 編號原取 20261932，但在派工期間被另一張單（OMMD-UTF8-ERROR）用掉，改為 20261933（commit a7af1e4f3）。
