**Task ID:** SA-352
**來源：** 任務分支 `SA-352-swe-20263127` 的 PR #1247 review agent FAIL（head 309c28db4c8aa1b9bbfb7fac9146d0f04f877b19），PR https://github.com/wusung/oh-my-moda/pull/1247
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-352｜實作缺陷｜伺服器列出含空白或控制字元的提示名（如 `bad name`）→ `prompt_command_names()` 仍將其列入 `system/init slash_commands`，且 `/mcp__<伺服器>__bad name` 可執行，違反 AC-314-13「不含 mcp__s__bad name」與 FR-314-07「含空白或控制字元的 prompt 不提供」。oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/prompts/mod.rs:556 僅過濾空名稱，未過濾空白／控制字元。
> SA-352｜實作缺陷｜`prompts/get` 逾時未如文件與 REQ-314 FR-314-12:oh-my-moda/crates/oh-my-moda-mcp/src/client.rs:305-307 用 `timeouts().request`（預設 600 秒，且可受 `MCP_TOOL_TIMEOUT` 覆蓋），而非 docs/usage.md:61-62 與 client.rs:304-305 註記所稱「固定 60 秒、不受 MCP_TOOL_TIMEOUT 影響」；例如 `MCP_TOOL_TIMEOUT=5000` 會在 5 秒後失敗，且未於逾時時送 `notifications/cancelled`（docs/usage.md:62）。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-352` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
