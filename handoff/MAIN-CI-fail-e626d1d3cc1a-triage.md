**Task ID:** MAIN-CI-fail-e626d1d3cc1a
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #207 合入 main（merge commit e626d1d3cc1a925a06cc956f032498ee27354e39）後，main push 的 CI 失敗，且相對合併前的基準（e626d1d3cc1a925a06cc956f032498ee27354e39^1）是新失敗：
> CI FAIL 49761163744 job=lint
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha e626d1d3cc1a925a06cc956f032498ee27354e39 --timeout 0 --baseline e626d1d3cc1a925a06cc956f032498ee27354e39^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat e626d1d3cc1a925a06cc956f032498ee27354e39` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**裁決：** 修正（不 revert）。`oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 802 行 > FILE_MAX 800，為新 lint 違規（不在 `scripts/module-baseline.json` 基準內），導致 `MODULE-LINT FAIL 1` → CI lint job FAIL → main CI 紅燈，擋出版。args.rs 在合併前已為 802 行，合併提交未動該檔；revert SA-078 不會降 args.rs 行數，故 revert 非正確止血方式。

**派給：** 新任務 swe（由推進器規則 10 以 `swe-fix-start.sh` 開 dev-N 在原分支修；main 上無現成 swe tab 負責 args.rs）。

**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e626d1d3cc1a-verify-fail.md`

**預計驗證方式：** swe 在 worktree 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；再跑 `python3 -I scripts/py/module_lint.py` 回 `MODULE-LINT OK`；以 `python3 -I scripts/py/task_pr.py open <TaskID>` 開 task PR 重推；CI lint job PASS。

**同步登錄 defect：** Source=defect，一句問題「main CI lint 因 args.rs 802 行超 800 上限失敗，需拆分 args.rs 子模組」，優先度最高（擋部署），依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e626d1d3cc1a-verify-fail.md`（不等 PM，triage 已自行派出修正）。
