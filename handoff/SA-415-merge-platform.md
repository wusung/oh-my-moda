**Task ID:** SA-415
**PR:** #1142 https://github.com/wusung/oh-my-moda/pull/1142
**分支：** SA-415-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-415-swe-20262796
**Head：** ecd468988eeb3b826d31527e2ca185e57bdb0252
**標題：** SA-415: deny 與 ask 規則支援比對工具參數
**開立：** task_pr.py 2027-01-01 01:59:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-415
**分支:** SA-415-swe-20262796

`deny` 與 `ask` 規則可以比對工具參數，寫法是 `Tool(param:value)`，與 Claude Code 相同（REQ-401）。

- 例如 `Agent(model:opus)`、`Bash(run_in_background:true)`、`Skill(args:secret)`、`mcp__github__create_pull_request(repo:acme*)`。
- 在任何自動放行（allow 規則、`acceptEdits`、`bypassPermissions`）之前判定，只會更嚴格；`allow` 不支援參數寫法。
- 代理定義的 `disallowedTools` 與 `--disallowedTools` 也支援；代理的規則會套用到它的子代理。
- PreToolUse hook 改寫參數後會重新判定；`--permission-prompt-tool` 改寫後不重新判定，與 Claude Code 相同。
- `ommd doctor` 會列出不生效的規則。

**行為改變：** `mcp__s(…)`、`mcp__s__*(…)` 這類對整個伺服器加參數的 `deny` 規則不再生效，啟動時會警告，請改成逐一列出工具。

## 測試

Commit `ecd468988`：

- oh-my-moda-config `--lib`：1342 項通過（run 53003270227）
- oh-my-moda-agent `--lib`：1730 項通過（run 53003630771）
- oh-my-moda-cli `--lib`：318 項通過（run 53003957851）
- oh-my-moda-cli `sa415_`：13 項通過（run 53004328768）
- oh-my-moda-cli `sa354_`：14 項通過（run 53004788497）
- oh-my-moda-cli `d183_`：12 項通過（run 53005262525）
- oh-my-moda-cli `d219_`：18 項通過（run 53005917097）
- oh-my-moda-cli `d103_`：29 項通過（run 53006670336）
- oh-my-moda-cli `d202_`：26 項通過（run 53007404340）
- oh-my-moda-cli `sa035_`：55 項通過（run 53010822365）
- oh-my-moda-cli `sa305_`：17 項通過（run 53011244420）
- oh-my-moda-cli `doctor`：14 項通過（run 53011629810）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1142 e6a0072934591e7838c7213288d32e060289625e（pr_merge.py）
