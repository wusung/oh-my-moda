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

## Reply（協調員裁決，2026-12-17）

**根因：** 部署二進位 ommd @ 78bf1e5c 建置自 release/v0.6.0 分支（Dec 15），該分支的 `args.rs` 不含 `--config` 旗標（無 `pub(crate) config: Option<PathBuf>`）。PR #247 (SA-079) 已合入 main（merge commit 40fb6ddf），新增 `args.rs` `--config <path>` 欄位、`setup.rs` 的 `load_config_file` / `apply_config_overrides` / `apply_config` 獨立函式，`main.rs` 呼叫 `setup::apply_config`。但 release/v0.6.0 未同步，故部署二進位不認識 `--config`，AC-022-01/02 全失敗。**這不是原始碼缺陷，也不是需求待釐清，是部署管線／版本同步問題：release/v0.6.0 落後於 main，未重新建置部署。** 不以「缺陷」登記 PM defect。

**裁決：** 修到好（擋出版，triage 裁決）。依 release.md 第 115-120 節 hotfix 流程：PM 執行 `bash scripts/release-plan.sh --hotfix v0.6.0 SA-079`，release.sh 從 v0.6.0 正式版 tag 重建 `hotfix/v0.6.1`，cherry-pick PR #247 合併（40fb6ddf），CI PASS 後部署並行槽並打正式版 v0.6.1，再以新二進位重跑 SA-079 驗收（AC-022-01、AC-022-02 皆須 PASS）。

**派發：** 派發 rel-swe 在 hotfix/v0.6.1 分支上執行同步＋重建＋重新驗收；完成後於本檔寫回執行結果與部署版本號。不直接 push main（handoff/ 為敏感路徑，需經 PR）；release/* 分支 agent 不得直接寫入（git-guard）。
