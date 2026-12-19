**Task ID:** SA-251
**來源：** 任務分支 `SA-251-swe-20261838` 的 PR #399 review agent FAIL（head b07bf688373202a40a59b017e9f62ac4ebcc20bc），PR https://github.com/wusung/oh-my-moda/pull/399
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-251｜實作缺陷｜AC-241-03 未落實:core_system_prompt.rs 未變更，缺少系統提示詞中主動建議標記待辦完成的指引（合併單宣稱已改，實際 diff 不含此檔）。
> SA-251｜實作缺陷｜`ommd todo` 子命令未接線:commands/mod.rs、args.rs、commands/dispatch.rs 三檔皆未變更，新增的 commands/todo.rs 無法被註冊與分派，為死碼（合併單宣稱已完成，實際 diff 不含此三檔）。
> SA-251｜實作缺陷｜編譯錯誤:crates/oh-my-moda-cli/src/session.rs:318 建構 SessionRecord 列出全部欄位但未補新增的 todos 欄位，cargo check --workspace 會編譯失敗，與 NFR-241-03 及「本機測試皆通過」的宣稱衝突。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-251` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #399 CI FAIL（run 50497162960）（head 4dc4c8f7254ad3fc5de1629a2087e5d78b2ea40d）
**來源：** 任務分支 `SA-251-swe-20261838` 的 PR #399 CI FAIL（run 50497162960）（head 4dc4c8f7254ad3fc5de1629a2087e5d78b2ea40d），PR https://github.com/wusung/oh-my-moda/pull/399
**失敗項目**：CI FAIL（run 50497162960）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50497162960 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-251` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
