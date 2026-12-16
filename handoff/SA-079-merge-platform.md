**Task ID:** SA-079
**PR:** #247 https://github.com/wusung/oh-my-moda/pull/247
**分支：** SA-079-swe-20261554
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261554
**Head：** 88cabcd1e8881bdc70c9b105bfe9f68e21065fea
**標題：** SA-079: 實作 --config 設定檔旗標
**開立：** task_pr.py 2026-12-17 04:57:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-079: 實作 --config 設定檔旗標

實作 `ommd --config <path>`，讀取 JSON/YAML 設定檔並套用至 CLI 參數（REQ-022）。

### 變更
- `crates/oh-my-moda-cli/src/args.rs`：新增 `--config <path>` 欄位（`Option<PathBuf>`）。
- `crates/oh-my-moda-cli/src/setup.rs`：新增 `load_config_file` / `apply_config_overrides` / `apply_config` 獨立函式；設定檔缺失或格式錯誤時印出 `Error: invalid config file` 並以非零退出碼結束；設定檔選項僅在對應 CLI 欄位未提供時覆寫（`model`、`max_tokens` 等）。
- `crates/oh-my-moda-cli/src/main.rs`：`apply_settings_arg` 之後呼叫 `setup::apply_config`；`main()` / `main.rs` 行數不變，未擴大已達基準上限的入口點。

### 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：全部通過（唯一 `build_plan_codex_extracts_model_from_toml` 為與本改動無關的既有 flaky 測試，單獨執行通過）
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 204，baseline 項目未變大

### 驗收條件
- AC-022-01：`ommd --config ./config.json --print "test"`，正確設定檔 → 設定載入成功（exit 0）。
- AC-022-02：`ommd --config ./invalid.yaml --print "test"` → `Error: invalid config file`，exit 1。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #247 40fb6ddf3600abf083cfbc62c256cb39d9c95146（pr_merge.py）
