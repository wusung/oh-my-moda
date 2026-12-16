**Task ID:** MAIN-CI-fail-41b923d90cb2
**From:** triage（wD:pF8）
**To:** swe（依 triage 派發）
**分類：** 實作缺陷
**Source:** defect（CI lint job 失敗，擋出版）

## Background
task／fix PR #218 合入 main（merge commit 41b923d90cb2b06a80f8cb738f91f87f629a0829）後，main push 的 CI 失敗，lint job FAIL。相對合併前基準（41b923d90cb2^1）是新失敗。

## Root cause
`oh-my-moda/crates/oh-my-moda-cli/src/args.rs` = **802 行**，超過 `FILE_MAX=800` lint 限制（AGENTS.md 程式碼結構：模組化）。`args.rs` 不在 `scripts/module-baseline.json` 裡，屬**新 lint 違規**，CI lint job 因此 FAIL。

PR #218（SA-089 purge command）給 `args.rs` 加了 3 行（`use crate::commands::purge::PurgeArgs;` import、`Purge(PurgeArgs)` Commands enum 變體、`mod purge` 註冊），使 args.rs 從 799 行超過 800 行上限。

`commands/purge.rs` = 645 行、`app.rs` = 720 行，均在限制內，無問題。

## 裁決
修正（不 revert）。派 swe 拆分 `args.rs` 子模組，使每個 `.rs` ≤ 800 行，並依 AGENTS.md 模組化規則「一個功能一個檔＋顯式清單一行一筆」重組。

建議拆分方式：將 `args.rs` 中與各子命令相關的 `clap::Args` 結構體拆到對應的 `commands/<名>/args.rs`（或 `commands/args/<名>.rs`），在 `args.rs` 僅保留頂層 `Args` Parser 與子命令 `Commands` enum 的分派宣告；每個新檔在對應模組的 `mod.rs` 清單加一行（依字母序插入）。拆檔不夾帶行為改動。

## 驗證方式
- `cargo check --workspace --tests` 通過
- `cargo test --workspace --no-fail-fast` 通過
- `python3 -I scripts/py/module_lint.py --report` 無新違規（args.rs 行數 ≤ 800，或已加入 baseline 並只下修）
- CI lint job PASS

## 派發
派 swe 從 main 開 worktree（依 skill reference/lifecycle.md §1），實作 args.rs 拆分，以 `python3 -I scripts/py/task_pr.py open <TaskID>` 開 task PR。

## 同步登錄 defect
已請 PM 登錄 defect（Source=defect，優先度最高／擋部署），不等 PM。

## 重驗：PR #232 merge-guard FAIL（head 36de29d8bb8e00d58cb7f23c759772282e1013e1）
**來源：** 任務分支 `MAIN-CI-fail-41b923d90cb2-swe-20261536` 的 PR #232 merge-guard FAIL（head 36de29d8bb8e00d58cb7f23c759772282e1013e1），PR https://github.com/wusung/oh-my-moda/pull/232
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-41b923d90cb2` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #232 merge-guard FAIL（head 3ede35f8a6c8609cc2019d2d0ccb509f57afa63c）
**來源：** 任務分支 `MAIN-CI-fail-41b923d90cb2-swe-20261536` 的 PR #232 merge-guard FAIL（head 3ede35f8a6c8609cc2019d2d0ccb509f57afa63c），PR https://github.com/wusung/oh-my-moda/pull/232
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-41b923d90cb2` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #251 merge-guard FAIL（head d51e41801d39902e8d30e8aa6aae35bff4c140c1）
**來源：** 任務分支 `MAIN-CI-fail-41b923d90cb2-swe-20261559` 的 PR #251 merge-guard FAIL（head d51e41801d39902e8d30e8aa6aae35bff4c140c1），PR https://github.com/wusung/oh-my-moda/pull/251
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-41b923d90cb2` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
