**Task ID:** D-079（REGRESS-e88564be6 回歸失敗，產品缺陷，REL_CAP 排隊中）
**From:** rel-triage（handoff/REGRESS-e88564be6-triage.md）
**To:** rel-swe-D-079（排隊，REL_CAP=2 已滿，待名額釋出後派工）
**Background:** 部署 e88564be6 後 D-079 回歸失敗（FAIL 7g）。MCP 伺服器核准狀態未正確追蹤：list 顯示「Pending approval」但 session 標記 proj=無、user=有不符；tool_result 回傳 mcp 工具不可用。產品缺陷，但本輪 REL_CAP=2 已由 D-086、D-122 佔滿，此單排隊等候名額釋出。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-079`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-079.sh`：驗收腳本（MCP 伺服器核准狀態測試）
- `oh-my-moda/src/`：MCP 伺服器核准／載入狀態追蹤邏輯
- `oh-my-moda/crates/`：MCP 相關 crate
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-e88564be6-triage.md D-079 段落，確認失敗項目（FAIL 7g）。
3. 等 REL_CAP 名額釋出（D-086 或 D-122 完成），再從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-079`。
4. 調查 MCP 伺服器核准狀態追蹤邏輯，修正 list 顯示與 session 標記不一致的問題。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-079: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-079` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply

**不需修：** lead 2026-12-28 重現後判定非產品缺陷，不派 swe。與 D-086 同一原因。只修版號判斷後 20/20 PASS。

**Done：** 腳本修正交 qa，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。
