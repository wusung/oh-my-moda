**Task ID:** D-429
**PR:** #1172 https://github.com/wusung/oh-my-moda/pull/1172
**分支：** D-429-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792
**Head：** f7ef2d4d6e99aa40108eba448af6c4ba3714e2a4
**標題：** 沙箱內不能改寫使用者的 MCP 設定檔
**開立：** task_pr.py 2027-01-01 09:18:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-429
**分支:** D-429-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792

沙箱內的命令不能再改寫存放 MCP 伺服器的使用者設定檔。

- 以前 `allowWrite` 含家目錄時，命令可以在 `~/.claude.json` 或舊檔 `~/.claude/mcp.json` 加入 MCP 伺服器，之後在沙箱外執行。
- 現在這兩個檔與 `~/.ommd.json` 在任何 `allowWrite` 之下都唯讀，明確列出該檔也一樣；不能改寫、建立或改名。
- 沙箱外的 `ommd mcp add --scope user` 照常寫入。

已知限制：`ommd purge` 以改名方式寫入 `~/.claude.json`，會使當時執行中命令的保護失效，不在本 PR 範圍。

本次修正（重推）：
- 與 main 衝突（PR #1172 與 main 無法合併，head 806649dd21），分類為實作缺陷。
- 在 worktree 內 `git merge main`，解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的兩處衝突：保留分支的 `mod d429_user_mcp_config;`，並納入 main 的 `mod d420_session_start_long;` 與 `mod sa415_param_rules;`，字母序與原註解佔位共存。
- 同步提交 `docs/notes/swe/D-429.md` 的 2027-01-01 swe-20262845 修正筆記。

`git log --oneline main..HEAD`：
f7ef2d4d6e D-429: 合併 main 並解決 tests/it/main.rs 衝突
806649dd21 Merge branch 'main' into D-429-swe-20262792
2ac1b7ad7d Merge branch 'TESTLIST-anchors' into D-429-swe-20262792
0b417712ae Merge branch 'main' into D-429-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
b3110c3c03 D-429: 測試補上層目錄、改名、明列 allowWrite 與 ~/.ommd.json
2dd24821fb D-429: 沙箱保護 ~/.claude.json 與舊檔 ~/.claude/mcp.json
cfa4cad9e3 D-429: 沙箱可改寫 ~/.claude.json 的重現測試

驗收條件：
- 沙箱內在任何 `allowWrite` 之下，`~/.claude.json`、`~/.claude/mcp.json`、`~/.ommd.json` 皆唯讀，不能改寫、建立或改名（d429_* 測試，4 項通過，QUICK PASS）。
- 沙箱外的 `ommd mcp add --scope user` 照常寫入 `~/.claude.json`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
