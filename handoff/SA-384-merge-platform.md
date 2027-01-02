**Task ID:** SA-384
**PR:** #1225 https://github.com/wusung/oh-my-moda/pull/1225
**分支：** SA-384-swe-20263024
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**Head：** 7cb0c42dca4c4ff520f3449f4ff2d283e4d01c09
**標題：** SA-384：修正 module_lint 新違規，將 mcp get run 拆分為子函式低於 100 行
**開立：** task_pr.py 2027-01-02 18:53:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384
**分支：** SA-384-swe-20263024
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20263131.md
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-verify-fail.md

本次修正與原因：
PR #1225 CI run 53278857484 job=lint FAIL（head ec811c1988，參見 handoff/SA-384-verify-fail.md：「CI FAIL 53278857484 job=lint」）。module_lint 新違規：`oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/get.rs::run` 105 行 > 單一函式上限 100 行，擋下合併前的 CI lint 門檻，分類為實作缺陷；只修本任務問題。

修正內容：
1. `oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/get.rs`：將 `run` 拆分為 `print_config_server`（設定檔伺服器輸出，含 OAuth 欄位與健康檢查）、`print_plugin_server`（外掛伺服器輸出）、`print_oauth_cfg`（OAuth 欄位列），`run` 自身低於 100 行；輸出文字與既有測試預期不變。
2. `scripts/module-baseline.json`：以 `--write-baseline` 下修既有收縮項，未新增任何違規項目。
3. `docs/notes/swe/SA-384.md`：補 `## 2027-01-02 swe-20263131` 節（結果／根因／教訓，引用 SA-384-verify-fail.md 原文）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 log --oneline main..HEAD`:

7cb0c42dca SA-384: 拆分 commands/mcp/get.rs::run 為子函式，消除 module_lint 單一函式超 100 行的新違規
ec811c1988 Merge branch 'main' into SA-384-swe-20263024
1b68d278d3 SA-384: 修正 merge main 後 McpServerEntry 缺 headers_helper 欄位與 McpServer::new 缺 source 參數的編譯錯誤
830fa27e19 SA-384: merge main 解決 PR #1225 與 main 的合併衝突
cdfd8d9d78 SA-384: 修正 sa384 測試斷言，移除 install 階段已不再於會話印出的停用訊息
26a4f340cd SA-384: 修正 CI 新失敗 3 項，更新 --json 報告欄位與安裝時 mcp_notified 測試斷言
d186e458d0 SA-384: 修正 plugin validate 指定清單檔時誤把整個 manifest 當 mcpServers 表
7b79719b74 SA-384: 修正 PR-B lint 失敗，拆分 install run 為子函式低於 100 行
dd449b0538 SA-384: 記錄 PR-B 編譯修正與教訓
37278e743c SA-384: 實作 PR-B：mcp list/get/remove 與 /mcp、plugin validate、安裝/更新告知與 --json 欄位

驗收條件（參照 handoff/SA-384-merge-platform.md B1/B2/B3）：
- module_lint：MODULE-LINT OK 1728，無新違規。
- GitHub quick-test（quick-test.yml）QUICK PASS：
  - d276_plugin_archive：14 passed（run 53286520602）
  - sa134_plugin_install_git：6 passed（run 53286754524）
  - sa384_plugin_mcp_policy：10 passed（run 53286995496）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
