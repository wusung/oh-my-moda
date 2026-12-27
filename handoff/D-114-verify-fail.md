**Task ID:** D-114
**來源：** 任務分支 `D-114-swe-20262298` 的 PR #693 review agent FAIL（head 922522365b32bce5f337bbc45f0b20798b579201），PR https://github.com/wusung/oh-my-moda/pull/693
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-114｜實作缺陷｜未信任資料夾的 `ommd -p --worktree <name>` 仍會執行 repo 設定指定的程式，違反 FR-293-11，有兩條路徑。(1) pager:`setup.rs:71-74` 以 `.status()` 執行 `git worktree add`，stdout 直接繼承終端機；`repo_git.rs` 的 `OVERRIDES`、`PROGRAM_KEYS` 都沒有處理 pager，也沒有加 `--no-pager`。`.git/config` 設 `pager.worktree=<程式>`，或 `pager.worktree=true` 加 `core.pager=<程式>`，在終端機執行時 git 就會啟動該程式。(2) 條件式 include:`runs_programs()` 只在主 checkout 查一次設定。repo 以 `[includeIf "gitdir:**/worktrees/**"]`（或 `onbranch:`）引入含 `filter.x.smudge` 的檔案時，檢查當下條件不成立而放行；`git workt

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-114` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #693 review agent FAIL（head 1c867273bba2923de029b17bb5d4bfc35b045a15）
**來源：** 任務分支 `D-114-swe-20262298` 的 PR #693 review agent FAIL（head 1c867273bba2923de029b17bb5d4bfc35b045a15），PR https://github.com/wusung/oh-my-moda/pull/693
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-114｜實作缺陷｜未信任資料夾執行 `ommd -p "/code-review …"` 時，`git diff` 會在 submodule 內再啟動 git，而 submodule 自己的設定沒有檢查，仍可執行其中指定的程式，違反 FR-293-11。`repo_git.rs:55-57` 只對 `status` 加 `--ignore-submodules=all`（註解已寫明 submodule 有自己的設定、上面沒有檢查），`diff` 沒有對應處理；`runs_programs()` 只查外層 repo。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-114` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #898 CI FAIL（run 52060084344）（head e3c9e28815a7fc82153daf757afeed83b2099148）
**來源：** 任務分支 `D-114-swe-20262516` 的 PR #898 CI FAIL（run 52060084344）（head e3c9e28815a7fc82153daf757afeed83b2099148），PR https://github.com/wusung/oh-my-moda/pull/898
**失敗項目**：CI FAIL（run 52060084344）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 oh_my_moda_agent::repo_git::tests::untrusted_diff_still_shows_submodule_pointer_changes run=52060084344 base=52000055040

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-114` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
