**Task ID:** BOOT-3
**PR:** #1073 https://github.com/wusung/oh-my-moda/pull/1073
**分支：** BOOT-3-swe-20262737
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-swe-20262737
**Head：** 173a16dcd44680983a4a8ec44695a6944b334af3
**標題：** PreToolUse 與 Stop hook 的輸入補上會話檔路徑
**開立：** task_pr.py 2026-12-31 12:53:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** BOOT-3（抽審退回的修正；REQ-004）
**分支：** BOOT-3-swe-20262737
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-3-swe-20262737.md

## 問題

依賴會話檔的 `Stop` hook 在 ommd 中從未生效：`PreToolUse` 與 `Stop` 的輸入沒有 `transcript_path`，hook 找不到會話檔就直接放行。Claude Code 的每個 hook 都會收到這個欄位。

## 結果

- `PreToolUse` 與 `Stop` 的輸入新增 `transcript_path`（會話檔的絕對路徑），與 `PostToolUse` 相同。
- `Stop` 執行時，會話檔已含這一回合的提問與工具呼叫。
- `--no-session-persistence` 沒有會話檔，因此沒有這個欄位；hook 照常執行。

## 位置

- `oh-my-moda-hooks/src/hook.rs`：新增 `HookPaths`，取代 `run_pre_tool_use` 的最後一個參數；`StopInput` 也使用它。
- `oh-my-moda-agent/src/loop_/`：`pre_tool_hook.rs`、`stop_hook.rs` 傳入會話檔路徑。
- 新測試：`oh-my-moda-cli/tests/it/boot3_hook_transcript.rs`。
- `boot3_hooks.rs` 有一項測試改名：它用測試自備的 hook 腳本，不是真正的 git-guard；斷言沒有改。
- `oh-my-moda-hooks` 的既有測試只改最後一個引數，斷言沒有改。
- 使用說明：`docs/usage.md`；筆記：`docs/notes/swe/BOOT-3.md`

## 不在本 PR

hook 腳本 `unexecuted-cmd-guard.sh` 讀取 ommd 會話檔格式的修正，由 `pr/unexecuted-cmd-guard-ommd` 處理。兩邊都合入後才重做驗收。

## 測試

GitHub Actions（quick-test），已併入 main：

Commit `173a16dcd`：

- oh-my-moda-hooks `--lib`：206 項通過（run 52903181117）
- oh-my-moda-cli `boot3_`：13 項通過（run 52903363491）
- oh-my-moda-cli `d202_`：26 項通過（run 52903637892）
- oh-my-moda-cli `d196_`：49 項通過（run 52903926978）
- oh-my-moda-cli `sa346_`：100 項通過（run 52904148388）

編譯檢查（hooks、agent、cli，含測試）與 `module_lint` 通過。全套測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1073 f48d2969d56233e37c1fda7fefe4dff5d7d55e36（pr_merge.py）
