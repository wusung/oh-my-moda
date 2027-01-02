**Task ID:** D-429
**PR:** #1172 https://github.com/wusung/oh-my-moda/pull/1172
**分支：** D-429-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792
**Head：** 1e7fb6c38e1cecdb6b06953b0fa2f239eb370ba8
**標題：** 沙箱內不能改寫使用者的 MCP 設定檔
**開立：** task_pr.py 2027-01-01 19:07:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-429
分支: D-429-swe-20262792
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-429-swe-20262922.md

本次修正（重推）：
- PR #1172 與 main 衝突（head 7fcea599ea），GitHub 無法合併；退回原因：衝突（實作缺陷，參考 handoff/D-429-verify-fail.md）。
- 在 worktree 內 `git merge main`，與最新 main（8886a4ef21）合併，並解決 oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs sa384 模組宣告衝突（HEAD 的 `// sa384` 佔位 vs main 的 `// d382`…`// d419` 佔位註解）；採 main 側註解佔位，保留分支的 `mod d429_user_mcp_config`，與 `mod d420_session_start_long`、`mod sa415_param_rules` 共存；分支已併入 main 的最新內容（commit 1e7fb6c38e）。
- 同步提交 docs/notes/swe/D-429.md 的 2027-01-01 swe-20262963 修正筆記，與修正同一個 commit（筆記／修正同一 commit，符合派工單 step 3）。
- 驗證：quick-test runner QUICK PASS，d429_* 測試 4 項通過（https://github.com/wusung/oh-my-moda/actions/runs/53129468596）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792 log --oneline main..HEAD`：
1e7fb6c38e D-429: 合併 main 並解決 PR #1172 與 main 的合併衝突；tests/it/main.rs 保留 d429_user_mcp_config，與 d420_session_start_long、sa415_param_rules 共存；同步提交 2027-01-01 swe-20262963 修正筆記
7fcea599ea Merge branch 'main' into D-429-swe-20262792
ec9f69a3f3 Merge branch 'main' into D-429-swe-20262792
fa699763db Merge branch 'main' into D-429-swe-20262792
1f8409d497 Merge branch 'main' into D-429-swe-20262792
361b33fe89 D-429: 合併 main 並解決 PR #1172 與 main 的合併衝突；tests/it/main.rs 保留 d429_user_mcp_config，與 d420_session_start_long、sa415_param_rules 共存；同步提交 2027-01-01 swe-20262885 修正筆記
95830f83dd Merge branch 'main' into D-429-swe-20262792
f7ef2d4d6e D-429: 合併 main 並解決 tests/it/main.rs 衝突
806649dd21 Merge branch 'main' into D-429-swe-20262792
2ac1b7ad7d Merge branch 'TESTLIST-anchors' into D-429-swe-20262792
0b417712ae Merge branch 'main' into D-429-swe-20262792
b3110c3c03 D-429: 測試補上層目錄、改名、明列 allowWrite 與 ~/.ommd.json
2dd24821fb D-429: 沙箱保護 ~/.claude.json 與舊檔 ~/.claude/mcp.json
cfa4cad9e3 D-429: 沙箱可改寫 ~/.claude.json 的重現測試

驗收條件：
- 沙箱內在任何 `allowWrite` 之下，`~/.claude.json`、`~/.claude/mcp.json`、`~/.ommd.json` 皆唯讀，不能改寫、建立或改名（d429_* 測試，4 項通過，QUICK PASS）。
- 沙箱外的 `ommd mcp add --scope user` 照常寫入 `~/.claude.json`。

已知限制：`ommd purge` 以改名方式寫入 `~/.claude.json`，會使當時執行中命令的保護失效，不在本 PR 範圍。
