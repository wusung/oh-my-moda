**Task ID:** SA-384
**PR:** #1225 https://github.com/wusung/oh-my-moda/pull/1225
**分支：** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**Head：** d186e458d017cba77f488137e7702c018aa3ac40
**標題：** 修正 plugin validate 指定清單檔時誤把整個 manifest 當 mcpServers 表
**開立：** task_pr.py 2027-01-02 06:01:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384（PR-B，CI 測試修正）
**分支:** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20263035.md
**前置:** PR-A 已由 #1158 合入 main（SA-384-swe-20262788）

本次修正與原因（CI run 53199574910 job=test 新失敗 9 項 `d263_plugin_placeholders::validate::*`，分類為實作缺陷）：

`commands/plugin/validate/mcp.rs::check_file` 在清單檔沒有 `mcpServers` 鍵時，以整個 manifest 物件逐欄位解析伺服器，導致 `plugin validate` 指定清單檔時對正常外掛清單誤報錯誤並結束碼 1（正確顯示、strict 檔案路徑、marketplace.json/plugin.json 兩路徑、plugin init 產生的清單等檔案路徑皆失敗）。

修正：`check_file` 僅在 manifest 含 `mcpServers` 鍵時檢查伺服器表；無該鍵時不檢查任何伺服器（不誤判整個 manifest），並補匯入 `serde_json::Value`。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 log --oneline main..HEAD`:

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

本機 `quick_test.py check oh-my-moda-cli` QUICK PASS（未 commit 改動已包含）；GitHub `quick_test.py test oh-my-moda-cli d263_plugin_placeholders::validate` QUICK PASS（run 53205679517，10 passed / 0 failed）。
