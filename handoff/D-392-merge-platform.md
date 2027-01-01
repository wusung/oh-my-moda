**Task ID:** D-392
**PR:** #1198 https://github.com/wusung/oh-my-moda/pull/1198
**分支：** D-392-swe-20262830
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-392-swe-20262830
**Head：** 568b801ddef91412ddf47fe4176fd7a9d612a983
**標題：** Glob 檢查 path 參數，避免 deny/blockReads 繞過；補 sort、100 筆上限與提示
**開立：** task_pr.py 2027-01-01 09:29:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-392：`Glob` 忽略 `path` 參數（AC-250-05-01），並補齊 REQ-250 §5.5 Glob 行為（FR-250-05-02/03/05，D-394 併入）。

## 變更
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs`
  - `input_schema` 新增選擇性 `path` 參數（`additionalProperties: false`，僅 `pattern` 必填）。
  - `file_use`：`path` 存在且非空時回傳 `FileUse::Path { key: "path" }`，否則維持 `FileUse::Glob { key: "pattern" }`，使 deny `Read(路徑)` 與 `blockReadsOutsideWorkingDirectories` 同時檢查 `path`，避免僅看 `pattern` 繞過（AC-250-05-01）。
  - `block.rs` / `scratchpad.rs` 的 glob 關鍵字同步優先讀取 `path`。
  - `invoke_filtered`：傳入 `sort`/`limit` 回 `InputValidationError`（FR-250-05-02/03）；不含 `/` 的樣式在任何深度比對檔名，含目錄部分只比該層，僅列檔案不列目錄（FR-250-05-05、D-394）；結果依 mtime 排序（舊在前），最多 100 筆並附提示 `notes`（FR-250-05-02）。
- 測試：新增 `oh-my-moda/crates/oh-my-moda-agent/src/tool/glob/tests.rs` 與 `oh-my-moda/crates/oh-my-moda-cli/tests/it/d148_rules.rs`（d392_glob_deny_checks_path_param、d392_glob_block_reads_checks_path_param）。
- `docs/notes/swe/D-392.md`：做法與測試結果。

## 驗收證據
- `cargo test -p oh-my-moda-agent glob --lib`：9 通過（本機）。
- `cargo test -p oh-my-moda-agent file_access --lib`：7 通過（本機，含 `output_is_unchanged_without_rules`）。
- `cargo test -p oh-my-moda-config block --lib`：37 通過（本機）。
- `module_lint.py`：OK，baseline 未調高。
- `quick_test.py test oh-my-moda-agent --lib tool::glob::tests`：QUICK PASS（GitHub run 53062190927）。
- `quick_test.py test oh-my-moda-cli d392`：QUICK PASS（GitHub run 53063445024）。

## 提交
commit b9609b8ab9（主），18c69439b1（修正控制組斷言）。
TASKPR OPEN

**已合入：** PR #1198 a2793e24787a628a79b449795d5fdf72520ef6e0（pr_merge.py）
