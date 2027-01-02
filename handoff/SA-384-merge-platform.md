**Task ID:** SA-384
**PR:** #1225 https://github.com/wusung/oh-my-moda/pull/1225
**分支：** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**Head：** ec811c1988d16061c9a71646981fe6d91825bded
**標題：** 修正 plugin validate 指定清單檔時誤把整個 manifest 當 mcpServers 表
**開立：** task_pr.py 2027-01-02 17:32:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384（PR-B，CI 測試修正）
**分支:** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20263035.md
**前置:** PR-A 已由 #1158 合入 main（SA-384-swe-20262788）

本次修正與原因（PR #1225 與 main 衝突，合入 main 前擋下；分類為實作缺陷）：

1. `git merge main` 解決 PR #1225 與 main 的合併衝突（head cdfd8d9d78）。衝突檔：`commands/mcp/get.rs`、`commands/mcp/health.rs`、`commands/plugin/validate.rs` 的 `mod` 聲明與 `McpServer::new` 簽名改動，已在 merge 時一併保留兩邊變更。
2. 修正 merge 後的 2 個編譯錯誤（`plugin_mcp.rs`）：`McpServerEntry` 初始化缺 main 新增的 `headers_helper` 欄位；`McpServer::new` 呼叫缺 main 新增的第 5 個 `source` 參數（`McpSource`，由 `Scope` 轉換而來）。

QUICK PASS（GitHub 工作流 quick-test.yml，已 commit 後跑）：
- d276_plugin_archive::failed_install_command_is_listed_on_stderr：PASS
- sa134_plugin_install_git::https_and_ssh_install_with_json：PASS
- sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start：PASS

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 log --oneline main..HEAD`:

ec811c1988 Merge branch 'main' into SA-384-swe-20263024
1b68d278d3 SA-384: 修正 merge main 後 McpServerEntry 缺 headers_helper 欄位與 McpServer::new 缺 source 參數的編譯錯誤
830fa27e19 SA-384: merge main 解決 PR #1225 與 main 的合併衝突
cdfd8d9d78 SA-384: 修正 sa384 測試斷言，移除 install 階段已不再於會話印出的停用訊息
26a4f340cd SA-384: 修正 CI 新失敗 3 項，更新 --json 報告欄位與安裝時 mcp_notified 測試斷言
d186e458d0 SA-384: 修正 plugin validate 指定清單檔時誤把整個 manifest 當 mcpServers 表
7b79719b74 SA-384: 修正 PR-B lint 失敗，拆分 install run 為子函式低於 100 行
dd449b0538 SA-384: 記錄 PR-B 編譯修正與教訓
37278e743c SA-384: 實作 PR-B：mcp list/get/remove 與 /mcp、plugin validate、安裝/更新告知與 --json 欄位

驗收條件（設計 §4 / REQ-333 FR-333-11/16/17，AC-333-09/12/13；本次只修 PR-B 驗證子項）：

- B1：`ommd mcp list`/`get`/`remove` 與 `/mcp` 列出已安裝外掛附的 MCP 伺服器並標示來源；`mcp remove` 對 `plugin:` 開頭名稱回覆改用 `plugin disable/uninstall`，exit 1。
- B2：`plugin validate` 複用 A1 `mcp::load` 規則檢查外掛 MCP 伺服器；`Found` 訊息列出非零元件數量；manifest 行內某個伺服器無效時整個外掛不載入。
- B3：`plugin install`/`update` 安裝完成後告知 MCP 伺服器；`mcp_notified` 安裝/更新時寫 `true`；`--json` 新增 `mcpServers`、`agents`、`commands` 三欄。
- `plugin_mcp::installed` 從登錄檔讀取已安裝外掛並呼叫同一個 `rows`；`list`/`get` 必須在健康檢查前呼叫 `notify`。
- `--json` 的 `agents`/`commands` 需透過 `component_counts` 從 `unsupported::counts` 取得。
