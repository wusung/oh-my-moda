**Task ID:** D-429
**PR:** #1172 https://github.com/wusung/oh-my-moda/pull/1172
**分支：** D-429-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792
**Head：** 2ac1b7ad7db67be1856035a53c1c2fbb06f3eeb0
**標題：** 沙箱內不能改寫使用者的 MCP 設定檔
**開立：** task_pr.py 2027-01-01 04:07:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-429
**分支:** D-429-swe-20262792

沙箱內的命令不能再改寫存放 MCP 伺服器的使用者設定檔。

- 以前 `allowWrite` 含家目錄時，命令可以在 `~/.claude.json` 或舊檔 `~/.claude/mcp.json` 加入 MCP 伺服器，之後在沙箱外執行。
- 現在這兩個檔與 `~/.ommd.json` 在任何 `allowWrite` 之下都唯讀，明確列出該檔也一樣；不能改寫、建立或改名。
- 沙箱外的 `ommd mcp add --scope user` 照常寫入。

已知限制：`ommd purge` 以改名方式寫入 `~/.claude.json`，會使當時執行中命令的保護失效，不在本 PR 範圍。

Commit `b3110c3c0`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1732 項通過（run 53019472943）
- oh-my-moda-cli `d429_`：4 項通過（run 53020325465）
- oh-my-moda-cli `sa353_`：18 項通過（run 53024171133）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
