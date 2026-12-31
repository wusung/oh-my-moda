**Task ID:** SA-316
**PR:** #968 https://github.com/wusung/oh-my-moda/pull/968
**分支：** SA-316-swe-20262608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-20262608
**Head：** 81162c72026e8bc253cad7297d4361ee1488ae6d
**標題：** 支援 MCP 伺服器白名單 allowedMcpServers 與黑名單空主機修正
**開立：** task_pr.py 2026-12-29 15:25:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-316
分支：SA-316-swe-20262608
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-316-swe-20262608
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-316-swe-20262608.md

git log --oneline main..HEAD：
81162c720 SA-316: 修正 allowedMcpServers 使用說明並補開發筆記
2a3f7dc22 SA-316: 以本機 stub 重寫 allowedMcpServers 整合測試（REQ-295）
1e4bbe261 SA-316: 文件允許清單 allowedMcpServers（REQ-295）
fe067827b SA-316: 補充 allowedMcpServers 整合測試（AC-295-02/03/05/07/10、mcp list、debug log）
87a8910fb SA-316: 刪除與 AC-115-18 相反的舊測試 empty_host_matches_nothing_real
50d629eaa SA-316: 補遺 allowedMcpServers 單元測試 allowed/tests.rs
b35734b28 SA-316: 支援 allowedMcpServers 白名單
585135bec SA-316: 黑名單變數值的整合測試補齊 AC-115-18
f1fb84552 SA-316: 黑名單網址的主機變數為空字串時擋下所有主機

改了哪些檔與原因：
- denied_mcp/url_match.rs：https://${V}/* 在 V 為空字串時擋下該 scheme 所有主機（AC-115-18）；新增 url_allows（白名單不忽略結尾 `/` 與查詢字串，較黑名單嚴格）。
- denied_mcp/allowed.rs + allowed/url_value.rs + allowed/tests.rs：allowedMcpServers / allowManagedMcpServersOnly 白名單（REQ-295）：層級聯集、managed-only、專案層未信任忽略、變數僅來自 managed env / 啟動環境、debug log 僅記錄變數名稱不記錄值。
- mcp_expand.rs：新增 expand_pieces 分段展開供白名單比對。
- commands/mcp/config.rs：mcp add / add-json 新增不符合白名單伺服器時拒絕、結束碼 1、不寫入設定檔（FR-295-09）。
- tests/it/sa316_denied_empty_host.rs：黑名單空主機整合測試（AC-115-18）。
- tests/it/sa316_allowed_mcp_servers.rs：白名單整合測試（AC-295-02/03/05/07/10、mcp list、debug log），全部用本機 127.0.0.1 stub。
- docs/usage.md：allowedMcpServers 使用說明（v0.12.0 起）。
- docs/notes/swe/SA-316.md：開發筆記。

驗收條件（GitHub quick_test 全部 PASS，0 項失敗）：
- oh-my-moda-config --lib denied_mcp：42 passed，run 52470049687
- oh-my-moda-config --lib mcp_expand：9 passed，run 52466524772
- oh-my-moda-cli sa316_：16 passed，run 52470929355
- oh-my-moda-cli denied_mcp：8 passed，run 52471180226
- oh-my-moda-cli d179_：11 passed，run 52471452923
- oh-my-moda-cli d151_：24 passed，run 52471739145
- oh-my-moda-cli d094_：2 passed，run 52472024354

**已合入：** PR #968 2295844ab91d6737100096cfbfdec136d28f273e（pr_merge.py）
