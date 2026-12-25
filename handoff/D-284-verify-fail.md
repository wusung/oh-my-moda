**Task ID:** D-284
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head 243916fe94e8469be8ac870c16c7fd3e13ff18e0），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜環境區塊仍讀行程目錄:agent.rs:560 經 environment_injection.rs:67 的 capture_environment() 以 std::env::current_dir() 取得 cwd、git_branch、git_dirty，run_messages（agent.rs:611）每次 run 重建 system prompt。主 session 執行 EnterWorktree 後，Bash 與檔案工具已在 worktree 執行，但下一輪系統提示仍宣告專案根目錄為 cwd 與其分支、dirty 狀態；子代理啟動時的環境區塊同樣錯誤。PR 前 set_current_dir 會連帶改變此處，屬本 PR 造成的回歸。PR 已把 Bash、判定、statusline 改讀 exec_cwd::current()，唯獨此處漏改，新增測試亦未覆蓋。修正:capture_environment 改讀 crate::exec_cwd::current()，並補「進入 worktree 後 env 區塊 cwd／branch 指向 workt

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #813 review agent FAIL（head baef5d32dfc220a5be73ce5f4317eba3c055ed36）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head baef5d32dfc220a5be73ce5f4317eba3c055ed36），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜主 session 切換 worktree 改為只寫 exec_cwd、不再 set_current_dir，但多個讀取點仍用行程目錄，造成回歸（下列路徑皆在 oh-my-moda/crates/ 下）。(1) 主 session EnterWorktree 後，hook 子行程未設 current_dir（oh-my-moda-hooks/src/hook/spawn.rs:24-42），仍在原目錄執行，stdin 的 cwd 卻是 worktree；例:PostToolUse hook 跑格式化或 `git add -A` 會改到主工作樹。子代理進入 worktree 時同樣如此。(2) 主 session EnterWorktree 後執行 `/code-review` 或 `/review`，ReviewEnv::from_cwd()（oh-my-moda-agent/src/code_review/git.rs:33-35，呼叫點 slash_commands.rs:200、203）讀行程目錄，審到主工作樹的 diff，不是 worktree 的變更。(

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
