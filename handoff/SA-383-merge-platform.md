**Task ID:** SA-383
**PR:** #843 https://github.com/wusung/oh-my-moda/pull/843
**分支：** SA-383-swe-20262454
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454
**Head：** 715136c55be1b7a8acf134bdfe63c6b57c201d4f
**標題：** SA-383: 外掛未支援元件警告
**開立：** task_pr.py 2026-12-26 07:07:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 變更
- 新增 `plugin/unsupported.rs`：未支援元件（MCP、LSP、代理、命令、monitors）數量統計與單行警告（REQ-333 FR-333-01）。載入時警告；安裝經 `load_plugin_dir` 載入，同樣只警告一次。
- `present()`：含任一 CC 支援元件即可安裝、載入與驗證；完全沒有元件才回報 `no plugins found`（FR-333-02）。`discover`、`discover_loadable` 改用此判定。
- `hooks::count` 改為 `pub(super)` 供共用。

## 不含
- 不實作 MCP、代理、命令的載入（SA-384、SA-385、SA-386）。

## 驗證
- 整合測試 `sa383_unsupported_components.rs` 6/6（修正前 4 項失敗、2 項通過）。
- 單元測試 `plugin::unsupported` 7/7；`plugin::` 23/23。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 4711 passed、0 failed、CARGO_EXIT=0。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
