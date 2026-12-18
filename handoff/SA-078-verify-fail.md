**Task ID:** SA-078
**來源：** 任務分支 `SA-078-swe-20261483` 的 PR #207 CI FAIL（run 49755199983）（head d006d9e12f8de00deb5d2f5378d07065e2e48d6e），PR https://github.com/wusung/oh-my-moda/pull/207
**失敗項目**：CI FAIL（run 49755199983）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49755199983 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-078` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #245 merge-guard FAIL（head 5f54fd5e65dbc3764d0a24f5a49aefb750bc42d1）
**來源：** 任務分支 `SA-078-swe-20261549` 的 PR #245 merge-guard FAIL（head 5f54fd5e65dbc3764d0a24f5a49aefb750bc42d1），PR https://github.com/wusung/oh-my-moda/pull/245
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-078` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #253 CI FAIL（run 49928103678）（head 74ae29b8a2642a76a8ca0f007cc50a73ee65448c）
**來源：** 任務分支 `SA-078-swe-20261562` 的 PR #253 CI FAIL（run 49928103678）（head 74ae29b8a2642a76a8ca0f007cc50a73ee65448c），PR https://github.com/wusung/oh-my-moda/pull/253
**失敗項目**：CI FAIL（run 49928103678）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49928103678 job=lint
> 此 head 的 CI 失敗先前與 main 459d1e010778 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-078` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #334 merge-guard FAIL（head eab03342a517060095f0bc964b0798a76a6c9cc5）
**來源：** 任務分支 `SA-078-swe-20261729` 的 PR #334 merge-guard FAIL（head eab03342a517060095f0bc964b0798a76a6c9cc5），PR https://github.com/wusung/oh-my-moda/pull/334
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-078` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
