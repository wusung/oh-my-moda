**Task ID:** SA-384
**PR:** #1225 https://github.com/wusung/oh-my-moda/pull/1225
**分支：** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**Head：** 7b79719b74538961c20fe9e3009471c0d55f3ae5
**標題：** SA-384: 外掛 MCP 伺服器的管理、驗證與安裝時告知
**開立：** task_pr.py 2027-01-02 05:05:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384（PR-B，lint 修正）
**分支:** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20263028.md
**前置:** PR-A 已由 #1158 合入 main（SA-384-swe-20262788）

本次修正與原因（PR-B lint 修正）：
CI job=lint 擋下 PR #1225（run 53192739122）：`commands/plugin/install.rs::run` 單一函式 107 行超過 FN_MAX 100，module_lint.py 回 MODULE-LINT FAIL。
修正：將 `run` 拆成 `fetch_plugin`、`load_plugin_and_announce`、`json_payload` 三個子函式，單一函式降至 100 行以下；module_lint.py MODULE-LINT OK，oh-my-moda-cli cargo check PASS，oh-my-moda-cli lib 測試 318 Pass / 0 Fail。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 log --oneline main..HEAD`:

7b79719b74 SA-384: 修正 PR-B lint 失敗，拆分 install run 為子函式低於 100 行
dd449b0538 SA-384: 記錄 PR-B 編譯修正與教訓
37278e743c SA-384: 實作 PR-B：mcp list/get/remove 與 /mcp、plugin validate、安裝/更新告知與 --json 欄位

驗收條件（設計 §4 / REQ-333 FR-333-11/16/17，AC-333-09/12/13）：

- B1：`ommd mcp list`/`get`/`remove` 與 `/mcp` 列出已安裝外掛附的 MCP 伺服器並標示來源；`mcp remove` 對 `plugin:` 開頭名稱回覆改用 `plugin disable/uninstall`，exit 1。
- B2：`plugin validate` 複用 A1 `mcp::load` 規則檢查外掛 MCP 伺服器；`Found` 訊息列出非零元件數量；manifest 行內某個伺服器無效時整個外掛不載入。
- B3：`plugin install`/`update` 安裝完成後告知 MCP 伺服器；`mcp_notified` 安裝/更新時寫 `true`；`--json` 新增 `mcpServers`、`agents`、`commands` 三欄。
- `plugin_mcp::installed` 從登錄檔讀取已安裝外掛並呼叫同一個 `rows`；`list`/`get` 必須在健康檢查前呼叫 `notify`。
- `--json` 的 `agents`/`commands` 需透過 `component_counts` 從 `unsupported::counts` 取得。
