**Task ID:** D-020
**PR:** #156 https://github.com/wusung/oh-my-moda/pull/156
**分支：** D-020-swe-20261387
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387
**Head：** 94bd91f1cb5894459c66fa998b1422bc7b971531
**標題：** 互動模式非法 UTF-8 輸入不終止 session (D-020)
**開立：** task_pr.py 2026-12-15 09:24:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-020：互動模式非法 UTF-8 輸入不終止 session

來源：GitHub issue wusung/oh-my-moda#3；交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-020-swe-20261387.md
分支：D-020-swe-20261387（commit 94bd91f1，基底 main 0275de11）

### 問題
tty 無 IUTF8 時，kernel 對多位元組字元退格只刪 1 byte，送出的行含殘缺 UTF-8 → `read_line` 回錯 → ommd exit(1)，session 直接終止。

### 修法（依 PM 裁決 a～c）
- (a) 新模組 `crates/oh-my-moda-cli/src/line_input.rs`：`read_until(b'\n')` 讀 bytes 後解碼，非法 UTF-8 以 `from_utf8_lossy` 呈現；TTY 上印警告（含 `stty iutf8` 提示）並丟棄該行，session 繼續。
- (b) 互動啟動時 best-effort `tcsetattr` 設 IUTF8（Linux／Android；其他平台 no-op；失敗忽略）。
- (c) 非 TTY stdin：維持 `Error reading input: stream did not contain valid UTF-8`＋exit 1，不吞錯。`--print` 路徑未改動。
- `interactive_loop` 只換呼叫點：函式 313→311 行，`scripts/module-baseline.json` 同步下修。

### 範圍外
- (d) 自繪行編輯：交 SA 另案。
- 權限 y/n 提示（agent `loop_.rs`）的 `read_line` 未改。
- IUTF8 設定於結束時不還原（IUTF8 為現代終端預設，無副作用）。

### 測試
- 新增 `line_input` 單元測試 4 項（合法行、非法行後下一行仍可讀、TTY 警告丟棄、非 TTY 回 InvalidData）。
- 新增 `tests/d020_invalid_utf8.rs`：非 TTY 餵殘缺 UTF-8 → exit 1＋明確錯誤。
- 本機：`cargo check --workspace --tests` CHECK_RC=0；`cargo test --workspace --no-fail-fast` TEST_RC=0（61 個 test binary 全 ok，642 passed）；`module_lint.py` MODULE-LINT OK。CI 為最終判定。
