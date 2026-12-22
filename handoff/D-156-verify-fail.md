**Task ID:** D-156
**來源：** 任務分支 `D-156-swe-20262258` 的 PR #648 CI FAIL（run 51147325369）（head 4f7e57fa9119a814a40840e0859aac9b7e6cf1d7），PR https://github.com/wusung/oh-my-moda/pull/648
**失敗項目**：CI FAIL（run 51147325369）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51147325369 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）
> 此 head 的 CI 失敗先前與main a2a866d6257f 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-156` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
