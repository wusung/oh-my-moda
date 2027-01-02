**Task ID:** SA-384
**PR:** #1225 https://github.com/wusung/oh-my-moda/pull/1225
**分支：** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**Head：** cdfd8d9d78fbbf9302da608f6f4127a8c5decfb0
**標題：** 修正 plugin validate 指定清單檔時誤把整個 manifest 當 mcpServers 表
**開立：** task_pr.py 2027-01-02 07:02:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384（PR-B，CI 測試修正）
**分支:** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20263035.md
**前置:** PR-A 已由 #1158 合入 main（SA-384-swe-20262788）

本次修正與原因（CI run 53206201016 新失敗 3 項，分類為實作缺陷）：

`d263_plugin_placeholders::validate::*` 9 項已在 d186e458d0 修正；run 53206201016 仍新失敗 3 項：
- `d276_plugin_archive::failed_install_command_is_listed_on_stderr`：`plugin install --json` 報告因 B3 新增 `mcpServers`、`agents`、`commands` 三欄，測試斷言仍期待舊 6 欄 → 更新排序清單。
- `sa134_plugin_install_git::https_and_ssh_install_with_json`：`--json` 同樣新增三欄，原 `contains` 全檔字串不再匹配 → 改為逐欄斷言。
- `sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start`：install 現在寫入 `mcp_notified: true`，strict 會話後 `notified(&registry)` 已為 true，首次會話不再重複告知，移除「停用：ommd plugin disable demo」於會話 stderr 的斷言。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 log --oneline main..HEAD`:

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

QUICK PASS（GitHub，已 commit 後跑）：
- d276_plugin_archive::failed_install_command_is_listed_on_stderr：run 53212017788 PASS
- sa134_plugin_install_git::https_and_ssh_install_with_json：run 53212352068 PASS
- sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start：run 53212982049 PASS
