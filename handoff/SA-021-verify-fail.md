**Task ID:** SA-021
**來源：** 任務分支 `SA-021-swe-20262506` 的 PR #885 CI FAIL（run 52025512765）（head 8d15f433dd63e7e89ae658c905bbf0fe7273d946），PR https://github.com/wusung/oh-my-moda/pull/885
**失敗項目**：CI FAIL（run 52025512765）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d015_add_dir_cli::bare_loads_instructions_from_added_directory,d103_skill_listing::no_skills_means_no_listing run=52025512765 base=52000055040

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-021` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
