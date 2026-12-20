**Task ID:** D-064
**來源：** 任務分支 `D-064-swe-20261966` 的 PR #497 CI FAIL（run 50582827843）（head 452c795f8dc4cd781976ade854d359f9c92c83d6），PR https://github.com/wusung/oh-my-moda/pull/497
**失敗項目**：CI FAIL（run 50582827843）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 6 d049_print_text_streaming::print_text_mode_long_generation_streams_past_read_timeout,d052_mcp_session_load::denied_mcp_servers_blocks_scoped_servers,d052_mcp_session_load::local_scope_wins_over_project_on_same_name,d052_mcp_session_load::local_server_from_mcp_add_is_loaded_in_print_sess

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-064` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
