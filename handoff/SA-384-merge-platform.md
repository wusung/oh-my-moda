**Task ID:** SA-384
**PR:** #1158 https://github.com/wusung/oh-my-moda/pull/1158
**分支：** SA-384-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788
**Head：** 8a1af8a62c0d85835ee06b0b2df6c44f4b4530c9
**標題：** 載入並啟動外掛附的 MCP 伺服器
**開立：** task_pr.py 2027-01-01 06:39:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-384
**分支:** SA-384-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-swe-20262815.md
**退回檔:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-384-verify-fail.md（PR #1158 與 main 衝突，GitHub 無法合併；分類：實作缺陷）

本次修正與原因：
- 在 worktree 內 `git merge main`（不 rebase），解決 PR #1158 與 main 的衝突；衝突集中於
  oh-my-moda/crates/oh-my-moda-cli/tests/it/d179_broken_settings_mcp.rs：
  main 把 s.session() 簽名加了第三個 None 參數，SA-384 分支補上外掛 MCP 伺服器
  「設定檔完好時 ok 會啟動」的正向對照；解法採 main 的簽名遷移並保留分支的正向對照。
- 同步檢附 sweep 筆記 docs/notes/swe/SA-384.md（2027-01-01 swe-20262815 節：結果、根因、教訓）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788 log --oneline main..HEAD`:

8a1af8a62c SA-384: 合併 main 並解決 PR #1158 與 main 的衝突
c1225c403d SA-384: 併入 main 並解決衝突
67a08a7bdb SA-384: 併入 main 並解決衝突
6606ad2a08 SA-384: 修正測試的比對方式（產品不改）
a8339e2bb9 Merge branch 'main' into SA-384-swe-20262788
cbc972ee78 SA-384: 補允許清單區分不同外掛同名伺服器的對照
5f8392268d SA-384: 允許清單接受外掛伺服器名稱，修正三項端到端測試
593480940f Merge branch 'main' into SA-384-swe-20262788
09c4ea5dd9 Merge branch 'main' into SA-384-swe-20262788
bd20f40109 Merge branch 'main' into SA-384-swe-20262788
9953005133 SA-384: 外掛 MCP 伺服器的端到端測試與使用說明（A4）
1458429a07 SA-384: 外掛的 MCP 伺服器併入會話、首次告知後啟動（A3）
7b8c96b227 SA-384: A2 測試改用 FR-299-05 清單內的憑證變數
1e6eb677f33 SA-384: 外掛 MCP 伺服器的變數代換與重複判定（A2）
c36d8164c1 SA-384: 解析外掛的 MCP 伺服器設定（A1）

驗收條件（SA-384-merge-platform.md，PR #1158 原說明）：
- 外掛附的 MCP 伺服器現在會載入並啟動（REQ-333 第 1 批）。升級後，已安裝且啟用的外掛所附的伺服器會開始執行。
- 讀取外掛根目錄的 `.mcp.json` 與清單的 `mcpServers`；工具名稱為 `mcp__plugin_<外掛>_<鍵>__<工具>`。
- 已安裝外掛第一次啟動伺服器前，在 stderr 告知命令或網址與引用的憑證類變數名稱。
- 沿用既有的政策、停用清單、資料夾信任與 `--strict-mcp-config`／`--bare`／`--safe-mode` 限制。
- 命令、參數、`env` 相同的伺服器只啟動一次；與其他來源重複時，以其他來源為準。
- 外掛檔案路徑不得離開外掛目錄；變數只代換一次；子程序收不到模型金鑰。
- 不含：`ommd mcp list`／`get` 與 `/mcp` 列出外掛伺服器、安裝時告知（下一個 PR）。

驗證（本輪，GitHub quick-test）：
- oh-my-moda-cli `sa384_`：19 項通過（run 53049111544）
- oh-my-moda-cli `d179`：11 項通過（run 53049555270，含先前衝突的 d179_broken_settings_mcp.rs）

不合併、不移除 worktree、不直接執行 gh；推進器之後會開 review tab 審查。

**已合入：** PR #1158 cc27c31917e1a480e1761b26a44833589c795a7d（pr_merge.py）
