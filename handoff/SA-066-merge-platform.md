**Task ID:** SA-066
**PR:** #145 https://github.com/wusung/oh-my-moda/pull/145
**分支：** SA-066-swe-20261358
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261358
**Head：** 14758ad08915436999d68c73657595b2bb6c9636
**標題：** SA-066 實作 ommd mcp 子命令群組
**開立：** task_pr.py 2026-12-15 05:20:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

實作 ommd mcp 子命令群組 (REQ-066 / SA-066)。

### 變更
- 新增 `crates/oh-my-moda-cli/src/commands/mcp/` 模組群：mod / config / add / add-json / add-from-claude-desktop / list / get / remove / login / logout / reset-project-choices / serve
- `args.rs`：加入 `Mcp(McpCommands)` 子命令
- `app.rs`：將 `async_command` 分派抽出為 `run_command`，避免超過模組行數上限
- `scripts/module-baseline.json`：下修 `app.rs::async_main` 基準 782→757

### 驗證
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：全數通過
- `scripts/py/module_lint.py`：exit 0

不合併、不移除 worktree。
