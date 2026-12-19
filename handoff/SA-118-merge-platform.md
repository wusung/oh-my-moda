**Task ID:** SA-118
**PR:** #369 https://github.com/wusung/oh-my-moda/pull/369
**分支：** SA-118-swe-20261796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-118-swe-20261796
**Head：** f988b6f073eea109ceab8702649aa110346618a8
**標題：** SA-118 Interrupt hook event (REQ-109)
**開立：** task_pr.py 2026-12-19 11:30:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-118（swe 實例 swe-20261796，分支 SA-118-swe-20261796）

## 分支
SA-118-swe-20261796（從最新 main 分出，HEAD f988b6f07）

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-118-swe-20261796/oh-my-moda

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-118-swe-20261796.md

## 本次修正與原因
實作 REQ-109 `Interrupt` hook event：當進行中的 turn 被中斷時觸發，並在事件 payload 中標明可機器判讀的中斷來源 `person`/`session`/`system`。

- 新增 `crates/oh-my-moda-hooks/src/interrupt.rs`：`InterruptSource`（person/session/system）、`InterruptDecision::Allow`、`Hooks::run_interrupt`。依 FR-109-07，hook 失敗僅記錄至 stderr 並回傳 `Allow`，不阻斷也不恢復已中止 turn；person 管道、session 來源、system 原因皆可在無法取得時留空或以 `unknown` 明示，不猜測、不偽造（FR-109-04/05/06）。
- `crates/oh-my-moda-hooks/src/hook.rs`：將 `HOOK_TIMEOUT`、`HookOutcome`、`non_empty`、`format_hook_failure`、`run_hook_command` 與 `Hooks.settings` 設為 `pub(crate)`，供 `interrupt.rs` 複用執行邏輯；模組文件補 `Interrupt`。
- `crates/oh-my-moda-hooks/src/lib.rs`：註冊 `pub mod interrupt;` 並重出 `InterruptDecision`、`InterruptSource`。
- `crates/oh-my-moda-hooks/src/interrupt/tests.rs`：新增 7 單元測試（無註冊時允許、person/session/system payload 欄位、scratchpad_dir 轉發、exit 2 / 非零 exit 不阻斷中斷）。
- `crates/oh-my-moda-cli/src/commands/hooks.rs`（新）：`ommd hooks` 列出全部可註冊事件（PreToolUse / Stop / Interrupt）與 settings 範例（AC-109-06）。
- `crates/oh-my-moda-cli/src/commands/mod.rs`：註冊 `pub(crate) mod hooks;`（字母序）。
- `crates/oh-my-moda-cli/src/args.rs`：`Commands` 新增 `Hooks` 變體。
- `crates/oh-my-moda-cli/src/commands/dispatch.rs`：新增 `Commands::Hooks` 分派。

`loop_.rs` 未接入 `run_stop`：那兩處為正常完成回合，依 FR-109-02 不得觸發 `Interrupt`；現階段程式碼中並無中斷訊號，`run_interrupt` 先以公開 API 形式提供，單元測試驗證行為。

## `git log --oneline main..HEAD`
f988b6f07 SA-118: 實作 Interrupt hook event (REQ-109)

## 驗收條件
- `cargo check --workspace --tests`：通過（worktree oh-my-moda）。
- `cargo test --workspace --no-fail-fast`：hooks crate 20/20 通過、CLI lib 57/57 通過；`sa201_paste_collapse` / `d018_input_echo` 為沙箱 PTY 環境問題（無法執行互動式 ommd），與本次 hooks 改動無關，CI 為最終判定。
- commit 訊息含 Task ID SA-118：已 commit f988b6f07。
- 未合併、未移除 worktree；不直接執行 gh，經 task_pr.py 開 PR。

## 附註
本 worktree 不含 `scripts/py`（非 git 追蹤），故以主樹 `/home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py` 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
