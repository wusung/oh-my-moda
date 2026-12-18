**Task ID:** SA-176
**PR:** #303 https://github.com/wusung/oh-my-moda/pull/303
**分支：** SA-176-swe-20261674
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-176-swe-20261674
**Head：** 657b670ba9899caedbce3a45d499403df46f8c92
**標題：** SA-176: cleanupPeriodDays 會話保留期清除（REQ-176）
**開立：** task_pr.py 2026-12-18 08:11:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
實作 REQ-176 `cleanupPeriodDays`（對齊 Claude Code settings 同名鍵）。

- **config**（`oh-my-moda-config/src/retention.rs`）：頂層 `cleanupPeriodDays`，整數 ≥1、預設 30；任一已載入層值不合法（0、字串、浮點、布林、負數）→ fail-closed，錯誤含鍵名與實際值（OQ-1）。managed 層優先；較高層變不可讀 → 保留期不可判定 → 不 sweep。
- **cli**（`oh-my-moda-cli/src/session/retention.rs`）：每進程一次背景 thread sweep，啟動不等待：
  - 超期 `<uuid>.json`（依 `last_used_unix`，缺則 `created_unix`）＋`<uuid>.messages.jsonl`，先 messages 後 record
  - 孤兒 `.messages.jsonl`、`plansDirectory` 下 `<uuid>-<seq>.md` 依 mtime
  - record 不可解析／兩欄皆缺 → 不刪；unlink 容忍 NotFound（並發 sweep）；單檔失敗只計數
  - `OMMD_DEBUG` 時 stderr 一行統計；永不寫 stdout
  - safe mode 或 settings fail-closed 時不 sweep（無法安全判定使用者設定）
- `setup::load_settings` 接線；README 註明預設 30 天的行為變更（changelog 由 PM 寫）。

## 與 REQ 的差異（請 review 確認）
- FR-176-10 寫「經 `section!` 載入路徑」：`settings.rs`（1529）與 `main.rs`（248）已在 module baseline 上限，不能再長，故改以獨立模組讀 `SettingsSource` 各層；驗證語意相同（fail-closed）。
- ommd 目前沒有 `--debug` 旗標，統計行以既有慣例 `OMMD_DEBUG` 啟用。
- record 不做 mtime 粗篩：AC-176-01 手放的 record mtime 是新的，粗篩會讓它不被刪除。

## 測試
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：exit 0，70 個 target、929 passed、0 failed
- 新增：config retention 7 項、cli session::retention 14 項（AC-176-01/02/05/06/07/08/09/10/12/13）、整合 `tests/session_retention.rs` 2 項（AC-176-03/04）
- 既有 `resume.rs`／`session_named_uuid.rs` fixture 的 1970／2023 時間戳改為當下時間（原本會被預設 30 天 sweep 刪掉，`legacy_placeholder_record_stays_resumable` 因此失敗過）
- 已知 flaky：`sa201_paste_collapse` 在全套負載下 PTY 逾時一次，單獨跑 3/3 通過，重跑全套通過；與本改動無關
- `module_lint.py`：MODULE-LINT OK

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #303 5c0e9bf9484372e594d64c498cc16f890b5c8d60（pr_merge.py）
