**Task ID:** SA-017
**來源：** 任務分支 `SA-017-swe-20262361` 的 PR #797 review agent FAIL（head be6258960f406153083ef9d1a422297c78a7eefb），PR https://github.com/wusung/oh-my-moda/pull/797
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-017｜實作缺陷｜AC-016-09 未達:`--disallowed-tools "mcp__*"` 不涵蓋 ListMcpResourcesTool／ReadMcpResourceTool（permission_rules/mcp.rs 已還原），測試改以裸名 `mcp` 替代（ac016_09）；AC-016-04 未依 PM 裁決（REQ-016 OQ-1）實作小寫別名與 stderr deprecation，改為不分大小寫且無提示，測試同步改寫（ac016_04）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
