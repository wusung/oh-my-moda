**Task ID:** D-167
**PR:** #884 https://github.com/wusung/oh-my-moda/pull/884
**分支：** D-167-swe-20262510
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-20262510
**Head：** 29ebd6b820ba5680710ed58fd7cd72a15e95ef0d
**標題：** D-167: -p 非 UTF-8 參數與 stdin 不再崩潰/誤報
**開立：** task_pr.py 2026-12-27 07:16:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-167
**分支:** D-167-swe-20262510
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-20262510
**Head:** 29ebd6b82

## 改動說明

D-167：修復 `ommd -p` 收到非 UTF-8 內容時的錯誤處理。

### 根原因
- `main.rs`：`std::env::args().collect()` 遇非 UTF-8 參數會 panic（結束碼 101）。
- `commands/default.rs`：`read_to_string` 錯誤被 `if let Ok(_)` 忽略，非 UTF-8 stdin 被誤報為「沒有提供 prompt」。

### 修改檔
1. `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`
   - 改用 `args_os()` 收集命令列參數，遇非 UTF-8 參數印 `ommd: error: command-line argument is not valid UTF-8: ...` 並 exit 1，不再 panic。
   - `collect_args_utf8()` 搬移至新子模組 `src/argv_utf8.rs`，使 main.rs 維持 module_lint 入口上限（≤200 行）。
   - 移除未使用的 `use std::env;`（由 `interactive.rs` 自行匯入）。

2. `oh-my-moda/crates/oh-my-moda-cli/src/argv_utf8.rs`（新檔）
   - 存放 `collect_args_utf8()`。

3. `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`
   - 所有 `read_to_string` 錯誤不再被忽略，印 `ommd: error: failed to read stdin as UTF-8: ...` 並 exit 1，不再誤報「沒有提供 prompt」。
   - 抽出 `read_stdin_replay()` 輔助函式，合併非互動區塊中的重複 replay 分支，使 `run` 函式行數降至模組 lint 基準以下。

4. `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`
   - 補上 `use std::env;`（`env::current_dir()` 需用）。

5. `oh-my-moda/crates/oh-my-moda-cli/tests/d167_print_invalid_utf8.rs`（新檔）
   - 4 個測試：非 UTF-8 參數、非 UTF-8 stdin、合法 UTF-8、空輸入。

6. `scripts/module-baseline.json`
   - 僅下修：`default.rs::run` 254→248，未調高。

7. `docs/notes/swe/D-167.md`（新檔，外層 docs/）
   - 任務記錄與測試結果。

## 驗收條件
- 非 UTF-8 參數：印編碼錯誤，exit 1，不崩潰、不送請求。
- 非 UTF-8 stdin：印編碼錯誤，exit 1，不誤報「沒有提供 prompt」。
- 合法 UTF-8：行為不變，不印編碼錯誤。
- 空輸入：行為不變，exit 2，印「--print requires a prompt」。

## 測試結果
```
cargo check --workspace--tests：通過
cargo test -p oh-my-moda-cli --test d167_print_invalid_utf8：
running 4 tests
test non_utf8_arg_exits_with_encoding_error ... ok
test non_utf8_stdin_exits_with_encoding_error ... ok
test empty_input_requires_prompt_exit_2 ... ok
test valid_utf8_arg_no_encoding_error ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```
```
python3 -I scripts/py/module_lint.py：MODULE-LINT OK 1105（baseline 僅下修，未調高）
```

PR 內不含 handoff/；未改 backlog／changelog；未合併 PR；未使用 --amend、rebase、force push。

**已合入：** PR #884 5fc0aab67557cb8a7db9bba19554f038ad1eb07e（pr_merge.py）
