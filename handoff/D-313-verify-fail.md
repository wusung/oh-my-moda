**Task ID:** D-313
**來源：** 推進器（pr_pump.py scan）：分支 `D-313-swe-20262586` 的 PR #955 與 main 衝突（head 5aae6f98740006bcf20a5e302e1a619f22f5942b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-313` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### lead 補充：解衝突的做法（2026-12-29）

**開工前提：先確認 PR #953（SA-355）已合入 main**（`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -20 main` 看得到）。還沒合入就先等，否則 `tool/agent.rs` 要再解一次。

1. `oh-my-moda-cli/tests/it/main.rs`：兩邊的 `mod` 都保留，依字母序。
2. `oh-my-moda-agent/src/tool/agent.rs` 的 `build_exec_agent`：兩邊都保留。SA-355 的 `session_rules`；D-313 的 `new_subagent()`、`parent_plan_mode`、`strip_plan_mode_tools`。
3. `oh-my-moda-agent/src/agent/loop_setup.rs::new_loop`：必須同時有 `session_rules`、`tool_filter`、`set_plugin_hooks`、`is_subagent`、`self.sync_parent_plan_mode()`。
4. `docs/notes/swe/SA-355.md` 中「子代理仍使用自己的 plan_mode」改為與主會話共用（D-313）。
5. 不得刪除任一邊的測試。在 GitHub 跑 `d313_`、`sa355_`、`sa035_`、`sa348_` 與 agent `--lib subagent`，run 編號寫進 Reply。

合併 commit 完成後先通知 lead 審查，審過才執行 `task_pr.py open D-313`。
