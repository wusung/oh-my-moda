**Task ID:** MAIN-CI-fail-41b923d90cb2
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #218 合入 main（merge commit 41b923d90cb2b06a80f8cb738f91f87f629a0829）後，main push 的 CI 失敗，且相對合併前的基準（41b923d90cb2b06a80f8cb738f91f87f629a0829^1）是新失敗：
> CI FAIL 49804248867 job=lint
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 41b923d90cb2b06a80f8cb738f91f87f629a0829 --timeout 0 --baseline 41b923d90cb2b06a80f8cb738f91f87f629a0829^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 41b923d90cb2b06a80f8cb738f91f87f629a0829` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply（triage 裁決，2026-12-16）

**根因：** `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` = **802 行**，超過 `FILE_MAX=800` lint 限制（AGENTS.md 程式碼結構：模組化）。`args.rs` 不在 `scripts/module-baseline.json` 裡，屬**新 lint 違規**，CI lint job（job=lint）因此 FAIL，擋 main 出版。

PR #218（SA-089 purge command）給 `args.rs` 加了 3 行（`use crate::commands::purge::PurgeArgs;` import、`Purge(PurgeArgs)` Commands enum 變體、`mod purge` 註冊），使 args.rs 從 799 行超過 800 行上限。`commands/purge.rs` = 645 行、`app.rs` = 720 行，均在限制內，無問題。

**裁決：** 修正（不 revert）。派 swe 拆分 `args.rs` 子模組，使每個 `.rs` ≤ 800 行，並依 AGENTS.md 模組化規則「一個功能一個檔＋顯式清單一行一筆」重組。拆檔不夾帶行為改動；純搬移另開 PR，PR 說明首行寫「大量刪除：純搬移…」，以 CI 測試清單與 main 相同為證據。

**派交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-verify-fail.md`（`**分類：** 實作缺陷`）。推進器自動開 dev-N 在原分支修；或依 skill reference/lifecycle.md §1 從 main 開 worktree＋swe-N（swe 上限 3，名額不足排隊）。

**預計驗證方式：**
- `cargo check --workspace --tests` 通過
- `cargo test --workspace --no-fail-fast` 通過
- `python3 -I scripts/py/module_lint.py --report` 無新違規
- CI lint job PASS

**同步登錄 defect：** 已 herdr agent prompt wD:pW「請登錄 defect：MAIN-CI-fail-41b923d90cb2、CI lint 失敗因 args.rs 802 行超 800 行上限，優先度最高（擋部署），依據 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-triage.md」；不等 PM。
