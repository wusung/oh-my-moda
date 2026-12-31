**Task ID:** SA-393
**PR:** #1088 https://github.com/wusung/oh-my-moda/pull/1088
**分支：** SA-393-swe-20262761
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-393-swe-20262761
**Head：** a7faa3b13a503f156e8f2732e39900905ee2d215
**標題：** 代理作為主會話時啟動它的內嵌 MCP 伺服器
**開立：** task_pr.py 2026-12-31 17:27:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-393
**分支:** SA-393-swe-20262761

SA-393 第 2 張。第 1 張讓代理定義的內嵌 MCP 伺服器在以 `Agent` 工具委派時啟動；這一張補上代理作為主會話的情況。

## 行為

- 以 `--agent`、設定 `agent` 或接回會話使代理成為主會話時，它的內嵌伺服器隨會話啟動與關閉。`-p` 與互動模式相同。
- 這些伺服器的工具不受代理 `tools` 限制，但受 `disallowedTools` 限制。`--mcp-config` 等其他伺服器照舊受 `tools` 限制。
- 與主會話的伺服器同名時使用主會話的，並警告一次。
- `--strict-mcp-config`、`--bare`、拒絕清單與資料夾信任照舊適用；呼叫工具照舊要核准。
- 主會話再委派的代理沿用這些伺服器，並受該代理自己的 `tools` 限制。

## 改動

- `register_mcp_tools` 建立 MCP 會話前，先把主會話代理的伺服器併入設定。
- 工具過濾條件多記一份「不受 `tools` 限制的伺服器」。
- 互動模式改成先套用代理、再登記 MCP，順序與 `-p` 相同。

`ommd agent-prompt` 與 `ommd subagent create` 仍不啟動內嵌伺服器。

## 測試

Commit `ecca46ab5`：

- oh-my-moda-cli `sa393_`：26 項通過（run 52938072628）
- oh-my-moda-cli `sa035_`：55 項通過（run 52938362531）
- oh-my-moda-cli `sa305_`：17 項通過（run 52938636859）
- oh-my-moda-cli `sa381_`：28 項通過（run 52938916180）
- oh-my-moda-agent `--lib`：1646 項通過（run 52939238905）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1088 83e5bfefc16d79e398ecffb88cfc4a6737ffc16a（pr_merge.py）
