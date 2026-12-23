**Task ID:** D-114
**PR:** #693 https://github.com/wusung/oh-my-moda/pull/693
**分支：** D-114-swe-20262298
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262298
**Head：** 922522365b32bce5f337bbc45f0b20798b579201
**標題：** D-114: 互動模式資料夾信任對話框（含 D-127 respawn --all）
**開立：** task_pr.py 2026-12-23 11:53:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
在還沒信任的資料夾啟動互動模式時，ommd 會先詢問；選 Yes 之前不執行專案的 hook、`statusLine`、git 設定中的程式或 MCP 伺服器，也不呼叫模型。實作 REQ-293（FR-293-01～12、14、16～18）與 D-127（FR-062-06）。

## 行為變更

1. 既有資料夾第一次啟動互動模式會詢問一次。`--background`、`attach`、`respawn`、`--remote-control` 也先判定信任；沒有終端機時以結束碼 1 結束。
2. `-p`、CI 與子命令不詢問，但專案設定檔的 `permissions.allow` 要先信任才生效，被忽略時 stderr 印一行說明。`deny`、`ask` 照常。
3. 以管線餵輸入、沒有加 `-p` 的腳本，須加 `--trust-workspace` 或設 `OMMD_TRUST_WORKSPACE=1`。

其他：
- 未信任時，ommd 執行的 git 不會啟動 repo 設定的程式（`core.fsmonitor`、hooks、`filter.*` 等）；repo 設有這類程式時略過 `git status`。
- 新增 `ommd respawn --all`：只重啟執行中的工作階段，未信任的略過且繼續執行。
- safe mode 的專案 `allow` 改依信任判定。
- `-p` 的 `/stats`、`/usage d`、`/usage w` 在 endpoint 未受信任時也可使用。

## 審查重點

- 判定只做一次：`oh-my-moda-cli/src/workspace_trust.rs` 的 `at_startup`，結果存在 `oh-my-moda-config/src/trust/session.rs`。
- 專案 `allow`：`settings/layer_merge/project_allow.rs`。
- git：`oh-my-moda-agent/src/repo_git.rs`。
- 背景工作階段的信任紀錄：`commands/background/trust.rs`。

`.mcp.json` 核准規則（D-137）沒有改變：信任資料夾不等於核准其中的伺服器。

## 測試

已併入 main，本機結果：

- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：2962 passed、0 failed、4 ignored
- `module_lint.py`：OK，基準下修兩項

新測試在 `tests/d114_*.rs`。約 40 個既有測試檔加上 `OMMD_TRUST_WORKSPACE=1`，會啟動伺服器或背景行程的測試加上逾時與清理。

d180 `path_prompts_are_safe` 與 sa210_fixed_bar `sigterm_restores_terminal` 在先前一輪高負載時各失敗 1 次，之後重跑 3 次與最後一輪完整測試都通過；根因未證實。

`oh-my-moda/tests/acceptance/` 沒有修改，驗收腳本的信任設定由 qa 另行處理。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
