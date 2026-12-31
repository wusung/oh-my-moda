# BOOT-3 筆記（swe-20262737）

## 結果
- `oh-my-moda-hooks` 新增 `HookPaths<'a>`（scratchpad_dir + transcript_path），`run_pre_tool_use` 最後一個參數改為 `paths: HookPaths<'_>`，輸入組建改用 `paths.add_to(&mut context)`；`StopInput.scratchpad_dir` 改為 `paths: HookPaths<'a>`，`run_stop` 同樣用 `add_to`。
- `loop_/pre_tool_hook.rs` 與 `loop_/stop_hook.rs` 從 `history_recorder.transcript_path()` 取會話檔路徑，與 `post_tool_hook.rs` 第 77 行同一取法，傳入 `HookPaths { scratchpad_dir, transcript_path }`。
- `oh-my-moda-hooks` 既有測試（hook/tests.rs、http/tests.rs、spawn/tests.rs、stop/tests.rs、timeout/tests.rs、failure/tests.rs）最後一個引數改為 `HookPaths::default()`，`StopInput` 補 `paths: HookPaths::default()`，斷言未動。
- `boot3_hooks.rs`：`a4_real_git_guard_blocks_git_stash` 改名 `a4_hook_deny_blocks_git_stash`，A4 說明改為測試自備 hook 腳本，真正的 git-guard 由 `tests/acceptance/BOOT-3.sh` 驗證。
- 新增 `boot3_hook_transcript.rs`：`stop_and_pre_tool_hooks_get_the_transcript`（PreToolUse 與 Stop 的 `transcript_path` 相同且為絕對路徑；Stop 時會話檔已含使用者提問 `boot3-run-this` 與 `echo boot3-tool-ran` 工具呼叫；假模型第一則文字為 `calling the tool` 與使用者提問分開，避免斷言誤過）、`no_transcript_without_session_persistence`（`--no-session-persistence` 時兩輸入無 `transcript_path` 但 `session_id` 有值、兩 hook 皆執行）；`run_print` 僅用 `-p` 與提問，不重複 `--print`；已在 `tests/it/main.rs` 依字母序註冊（`boot3_hook_transcript` 在 `boot3_hooks` 前）。
- `docs/usage.md`：Stop hook 說明補充 `transcript_path` 欄位。

## 原因
ommd 的 Stop hook `unexecuted-cmd-guard.sh` 找不到會話檔，從未生效；Claude Code 每個 hook 都會收到 `transcript_path`，ommd 僅 PostToolUse 有，缺 PreToolUse 與 Stop。

## 做法
依交付單「要做的事」1～7，以 Edit/Write 逐檔修改；本機不跑 cargo test/build，以 `quick_test.py check` 三個 crate 做 `cargo check --tests`（QUICK PASS local），`module_lint.py` 為 MODULE-LINT OK。

## 教訓
- `d214_support::stub::Reply` 只有 `Whole/Stream/Shredded`，要串流 JSON 值回覆須用 `d217_support::stub::{Stub, Reply::Json}`。
- 本地 cargo 編譯受 `cargo-limit.sh` 名額（最多 2）與 `cargo_gate.py` 閘門（只在 `-wt` worktree 放行 check/test）管制，須用主 tree 的 `scripts/py/quick_test.py`，名額被他處占用時會排隊。
