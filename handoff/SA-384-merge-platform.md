**Task ID:** SA-384
**PR:** #1158 https://github.com/wusung/oh-my-moda/pull/1158
**分支：** SA-384-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788
**Head：** c1225c403d51dc367ce26ba3c7f1247411a60cd3
**標題：** 載入並啟動外掛附的 MCP 伺服器
**開立：** task_pr.py 2027-01-01 02:53:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384
**分支:** SA-384-swe-20262788

外掛附的 MCP 伺服器現在會載入並啟動（REQ-333 第 1 批）。升級後，已安裝且啟用的外掛所附的伺服器會開始執行。

- 讀取外掛根目錄的 `.mcp.json` 與清單的 `mcpServers`；工具名稱為 `mcp__plugin_<外掛>_<鍵>__<工具>`。
- 已安裝外掛第一次啟動伺服器前，在 stderr 告知命令或網址與引用的憑證類變數名稱。
- 沿用既有的政策、停用清單、資料夾信任與 `--strict-mcp-config`／`--bare`／`--safe-mode` 限制。
- 命令、參數、`env` 相同的伺服器只啟動一次；與其他來源重複時，以其他來源為準。
- 外掛檔案路徑不得離開外掛目錄；變數只代換一次；子程序收不到模型金鑰。

不含：`ommd mcp list`／`get` 與 `/mcp` 列出外掛伺服器、安裝時告知（下一個 PR）。

## 測試

Commit `c1225c403`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1336 項通過（run 53014399886）
- oh-my-moda-agent `--lib`：1731 項通過（run 53016209673）
- oh-my-moda-cli `--lib`：318 項通過（run 53019347272）
- oh-my-moda-cli `sa384_`：19 項通過（run 53019870455）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
