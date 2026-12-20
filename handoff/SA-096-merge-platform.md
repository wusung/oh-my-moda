**Task ID:** SA-096
**PR:** #486 https://github.com/wusung/oh-my-moda/pull/486
**分支：** SA-096-swe-20261949
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261949
**Head：** 03efed610182b7dd347d17decf0aca26ff1b3e68
**標題：** Redo 實作 statusLine 執行端（REQ-076 AC-01～06）
**開立：** task_pr.py 2026-12-20 12:41:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-096（Redo：驗收失敗退回）
**分支：** SA-096-swe-20261949
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261949
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-swe-20261949.md；修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-swe-20261967.md

## Commits（git log --oneline main..HEAD）
```
03efed610 SA-096: 合入 main 解 lib.rs 模組宣告衝突（statusline＋turn_interrupt 並存）
b83db3ec4 SA-096: Redo 實作 statusLine 執行端（REQ-076）
```

## 本次修正（修正單 SA-096-swe-20261967：PR #486 與 main 衝突）
- `git merge main`（未 rebase）：唯一衝突在 `crates/oh-my-moda-cli/src/lib.rs`，main 新增 `pub mod turn_interrupt;` 與本分支 `pub mod statusline;` 在同一位置，兩行依字母序並存；args.rs、interactive.rs、settings.rs 自動合併。
- 合併後實測：`cargo check --workspace --tests` EXIT=0；`cargo test --workspace --no-fail-fast` TEST_EXIT=0，115 個 suite 1584 passed／0 failed（`tests/sa096_statusline.rs` 5 passed）；`module_lint` MODULE-LINT OK 415（interactive.rs 794 行、settings.rs 1514 行）。
- 筆記：`docs/notes/swe/SA-096.md` 新增 `## 2026-12-20 swe-20261967`。

## 退回原因 → 修正（docs/acceptance/SA-096.md，PM 2026-12-20 08:55 更正判定）
| 退回原文 | 修正 |
|---|---|
| 「`used_percentage` 在 crates 中零命中」 | `statusline/payload.rs`：stdin JSON 帶 `context_window.{total_input_tokens,total_output_tokens,context_window_size,used_percentage,remaining_percentage,current_usage}`，以及 `model.{id,display_name}`、`cwd`、`workspace.{current_dir,project_dir,added_dirs}`、`session_id`、`session_name`、`transcript_path`、`version`、`output_style.name`、`cost.*`、`exceeds_200k_tokens` |
| 「沒有任何程式會執行 `statusLine.command`、以 stdin 傳 JSON」 | `statusline/exec.rs`：`sh -c` 執行，JSON 經 stdin 傳入，每次注入 `COLUMNS`／`LINES`；互動模式在提示框上方顯示輸出，停在提示框時用 ESC 7／ESC 8 就地更新 |
| 「套用 5 秒逾時」 | 逾時 5 秒以 SIGKILL 終止整個 process group（`sh -c` 底下的 `sleep` 一併終止），保留上一次輸出；stdout 上限 64KB |
| 「過濾控制字元」 | `statusline/sanitize.rs`：只放行 SGR 與 OSC 8；OSC 52、其他 CSI／OSC／ESC、C0（`\n` 除外）、DEL、C1 一律移除 |
| 「refreshInterval 與 300ms 合併」 | `statusline/worker.rs`：300ms debounce 合併觸發；會話開始與 `command` 變更立即執行；新事件取消執行中的腳本；`refreshInterval` > 0 時從上次開始執行起每 N 秒重跑 |
| 「AC-06 有 CLI 子命令可以黑箱測」 | clap 把 `StatusLine` 變體命名為 `status-line`，`ommd statusline delete` 被當成 prompt 送給模型；加上 `#[command(name = "statusline")]` |
| （附帶發現） | `Settings` parse 從未讀 `statusLine` 區段，設定永遠是 Default；在 `settings.rs` 補一行 `section!("statusLine", …)`，並刪一列空行，維持基準 1520 行 |

## 驗收條件與測試
- `tests/sa096_statusline.rs`（真實 pty 啟動 `ommd --interactive`、隔離 HOME）：AC-076-01（顯示 `[test]`）、AC-076-02（stdin JSON 有 5 個欄位）、AC-076-03（refreshInterval 1，3.6 秒內至少執行 3 次）、AC-076-04（`sleep 30`：`/help` 在 3 秒內回應；5 秒後 sleep 子行程已終止）、AC-076-05（OSC 52 與 `ESC[2J` 不會送到終端）、AC-076-06（`ommd statusline delete` 移除 `statusLine`）：5 passed
- `src/statusline/tests.rs` 單元測試：消毒、排版、payload、逾時 kill process group、輸出上限、debounce 合併、refresh、取消：12 passed
- `cargo check --workspace --tests`：EXIT=0
- `cargo test --workspace --no-fail-fast`：108 個 suite，1524 passed／0 failed（TEST_EXIT=0）
- `module_lint`：MODULE-LINT OK 399（interactive.rs 800 行、`interactive_loop` 未變長、settings.rs 1520 = 基準）

## 未做項目與原因
- rate-limit `resets_at`、prompt cache `expires_at` 觸發，以及 `rate_limits.*`、`prompt_cache.*`、`effort`、`vim`、`pr`、`worktree` 欄位：ommd 目前沒有這些資料來源（prompt caching 是 SA-156，Pending）。不在 AC-01～06 範圍。
- `hideVimModeIndicator`：設定可以讀取，但主 REPL 沒有 vim 模式指示，所以不用處理。
- `cost.total_cost_usd`／`total_api_duration_ms`／`total_lines_*` 固定為 0：ommd 沒有累計來源（`/usage` 是 SA-100，Redo）。
- token 用量用對話紀錄估算（`history::entry_tokens`，與 `/context` 同源），不是 API 回傳的 usage。
- 已知限制：使用者輸入超過一列而換行時，就地更新可能偏移一列。下一個提示框會重印，畫面恢復正常。

## qa 重驗建議
在 herdr pane 以 `ommd` 互動模式重驗 AC-01～05：設定 `~/.ommd/settings.json` 的 `statusLine`；AC-06 用 `ommd statusline delete` 或互動模式的 `/statusline delete`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #486 131fbce0622201d5bbbd51576b21cbc0e2b8cf38（pr_merge.py）
