**Task ID:** D-086（REGRESS-e88564be6 回歸失敗，產品缺陷）
**From:** rel-triage（handoff/REGRESS-e88564be6-triage.md）
**To:** rel-swe-D-086
**Background:** 部署 e88564be6 後 D-086 回歸失敗（FAIL 2a、3c）。~/.ommd.json projects.<cwd> 的 enabledMcpjsonServers 設定後，該會話與下一個 -p 會話皆不載入 MCP 伺服器（tool_result=['No such tool available: mcp...']，已執行=False）。FAIL 2a：enabledMcpjsonServers → 載入：已執行=True 但實際未載入。FAIL 3c：回答 y 後該會話載入（[]），下一個 -p 會話不再詢問即載入（[]）。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-086`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-086.sh`：驗收腳本（MCP 核准／載入測試）
- `oh-my-moda/src/`：MCP 伺服器載入邏輯（enabledMcpjsonServers 設定讀取與生效）
- `oh-my-moda/crates/`：MCP 相關 crate（settings 解析、伺服器啟動）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-e88564be6-triage.md D-086 段落，確認失敗項目（FAIL 2a、3c）。
3. 從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-086`。
4. 調查 enabledMcpjsonServers 設定讀取與生效邏輯，修正使專案層 enabledMcpjsonServers 在該會話與後續 -p 會話皆正確載入 MCP 伺服器。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-086: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-086` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply

**不需修：** lead 2026-12-28 重現後判定非產品缺陷，不派 swe。main 版號改為 `0.0.0-main.g<hash>`，腳本誤判為舊版而呼叫已不存在的 `mcp` 工具。只修版號判斷後 16/16 PASS，`.mcp.json` 核准正常。

**Done：** 腳本修正交 qa，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。
