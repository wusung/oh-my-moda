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

## 重驗：PR #813 review agent FAIL（head 40c83b8341a5b7634afa30dd83c7ba05a87367d1）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head 40c83b8341a5b7634afa30dd83c7ba05a87367d1），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜下列路徑皆在 oh-my-moda/crates/ 下，均可重現。(1) 子代理可刪掉主 session 正在使用的 worktree:`scope_unit`（oh-my-moda-agent/src/tool/worktree_access/state.rs:75-78）把主 session 的狀態（含 `Entry::Created`）複製給子代理。主 session 以 `name` 進入 worktree（無變更）後呼叫 Agent，子代理執行 `ExitWorktreeTool {action:"remove"}`，通過驗證並刪除目錄與分支（tool/exit_worktree_tool.rs:103-106），但只清子代理的狀態與目錄。主 session 的 exec_cwd 與會話狀態仍指向已刪目錄，之後 Bash 以該目錄為 `current_dir` 啟動失敗（tool/bash.rs:108-111）。PR 前全域狀態與行程目錄會一併回到原目錄。違反 D-284 派工「ExitWorktree 只改寫呼叫者單元的狀態、子代理不得改變主 ses

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #813 CI FAIL（run 51694998185）（head 554d4872183600a7a44e5c1b7779a0353b78305b）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 CI FAIL（run 51694998185）（head 554d4872183600a7a44e5c1b7779a0353b78305b），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：CI FAIL（run 51694998185）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51694998185 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #813 review agent FAIL（head 7a2b70f129b3a60b7a310e371abfa38084611029）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head 7a2b70f129b3a60b7a310e371abfa38084611029），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜主 session 進入 worktree 後，Interrupt hook 仍拿到原專案目錄並在該處執行:oh-my-moda/crates/oh-my-moda-cli/src/turn_interrupt.rs:48 的 TurnInterruptConfig::for_session 仍用 std::env::current_dir()，而本 PR 已讓 EnterWorktree 不再呼叫 set_current_dir。重現:設定 Interrupt hook（例如 `pwd >> /tmp/h.log; git status`），互動模式主 session 執行 EnterWorktree，下一回合按 Esc（或 ommd stop、逾時）；run_agent_turn（turn_interrupt.rs:187，goal 評估走 interactive/goal_loop.rs:193）把行程目錄傳給 oh-my-moda-hooks/src/interrupt.rs:75 的事件 cwd，新增的 oh-my-moda-hooks/src/hook

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #813 review agent FAIL（head 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜主 session 切換 worktree 只改 exec_cwd、不再改行程目錄，但仍有子行程繼承行程目錄，屬既有行為退化（REQ-189 FR-189-03 切換當前工作目錄）。重現 1:設定 statusLine.command 為 `git branch --show-current`，互動模式呼叫 EnterWorktree → 狀態列仍顯示原分支（stdin JSON 的 cwd 卻是 worktree），原因是 `oh-my-moda/crates/oh-my-moda-cli/src/statusline/exec.rs:50-64` 啟動 `sh -c` 未設 current_dir。重現 2:`ommd --worktree x` 啟動（`setup.rs:90` 把行程目錄切進 worktree），再呼叫 ExitWorktree `{action:"remove"}` → `tool/exit_worktree_tool.rs:103` 先刪目錄，`:161` 只呼叫 exec_cwd::set，行程目錄停在已刪除的目錄；之後 status

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #813 review agent FAIL（head 2556936c559ab1d07fa6d7b6769792fe22e22a11）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head 2556936c559ab1d07fa6d7b6769792fe22e22a11），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜D-285 部分:子代理的模型串流進入主 TUI 與主對話進度列。`oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs:282` 讓子代理 `render_tool_events=true`，但 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/interrupted.rs:19-39` 的 `generate_once` 只看 `render_tool_events`、未套 `suppress_spinner`。重現:互動模式（TTY、固定底部區啟用、未開 forward_subagent_text）讓主 session 呼叫 Agent，子代理回覆任一段文字 → `live_reply::begin/observe/end(true)` 經 `oh-my-moda/crates/oh-my-moda-cli/src/live_reply.rs:52-60` 把子代理文字以主回覆的 `● ` 區塊即時印進對話區；同時 `stream_status::generate(

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #813 review agent FAIL（head 09245f5df24a140f0e87558bd8a41f56f8e4788f）
**來源：** 任務分支 `D-284-swe-20262418` 的 PR #813 review agent FAIL（head 09245f5df24a140f0e87558bd8a41f56f8e4788f），PR https://github.com/wusung/oh-my-moda/pull/813
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-284｜實作缺陷｜`/copy` 寫檔的相對路徑仍以行程目錄解析:`oh-my-moda/crates/oh-my-moda-agent/src/copy_command.rs:180` 的 `CopyIo.cwd` 用 `std::env::current_dir()`。重現:`ommd` 在主工作樹啟動，主 session 執行 EnterWorktree，之後 `/copy`，在選擇器按 `w`（或剪貼簿失敗後改寫檔），輸入相對路徑如 `docs/notes.md`。結果:`copy_command.rs:124` 接到原專案目錄，`:98` 以 `fs::write` 直接覆寫主工作樹的同名檔（未提交內容遺失），worktree 內沒有該檔；直接按 Enter 的預設檔也建在主工作樹。PR 前 EnterWorktree 會 `set_current_dir`，寫在 worktree 內，屬本 PR 造成的回歸（REQ-189 FR-189-03；派工單 D-284-285-swe-20262418.md 要求相對路徑讀呼叫者單元目錄，讀 `current_dir()` 的

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-284` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
