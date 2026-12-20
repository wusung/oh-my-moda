**Task ID:** SA-118
**PR:** #480 https://github.com/wusung/oh-my-moda/pull/480
**分支：** SA-118-swe-20261938
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-118-swe-20261938
**Head：** 26294546c7aa978011e1851627cdfaeb633bb382
**標題：** Redo 將 Interrupt hook 接上 turn 中斷路徑（Esc/SIGINT、ommd stop、逾時）
**開立：** task_pr.py 2026-12-20 10:31:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task
- **Task ID:** SA-118（Redo：PM 2026-12-20 判 ACCEPTANCE FAIL，實作缺陷）
- **分支:** SA-118-swe-20261938
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-118-swe-20261938
- **交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-118-swe-20261938.md
- **REQ:** docs/requirements/sa/REQ-109-interrupt-hook.md

```
$ git log --oneline main..HEAD
26294546c SA-118: Redo 將 Interrupt hook 接上 turn 中斷路徑
```

## 退回原因 → 修正
| 退回原因（docs/acceptance/SA-118.md PM 更正段） | 修正 |
|---|---|
| `Hooks::run_interrupt` 除定義檔與測試外沒有呼叫者；`InterruptSource` 未被建構 | 新增 `oh-my-moda-cli/src/turn_interrupt.rs`：turn 期間監看中斷來源，中斷時先丟棄 turn future，再以對應 `InterruptSource` 呼叫 `run_interrupt`。互動 turn（interactive.rs）、`/goal` 迴圈（goal_loop.rs）、`-p`（default.rs）皆經此執行 |
| 使用者 Esc → person | TTY 上 Esc 監看（`turn_interrupt/esc_watch.rs`，`channel:"keyboard"`）；SIGINT／Ctrl+C（`turn_interrupt/signals.rs`，`channel:"signal"`，turn 結束即還原原訊號處置，提示列 Ctrl+C 行為不變） |
| 其他 session 停止 → session | `ommd stop <id>`（`commands/background/stop.rs`）對執行中 turn 寫中斷要求（`turn_interrupt/stop_request.rs`，`OMMD_INTERRUPT_DIR`／`~/.moda/interrupts`）；`source_session` 取要求方 `OMMD_SESSION_ID`，不可得為 `"unknown"`。不存在且未執行的 id 仍回 not found（既有測試不變） |
| 系統逾時 → system | `OMMD_TURN_TIMEOUT_SECS`（`reason:"timeout"`）；SIGTERM（`reason:"shutdown"`） |
| hook 失敗不阻斷也不恢復中斷 | `run_interrupt` 結果忽略；turn future 已先 drop（Bash 行程群組由既有 TreeGuard／kill_on_drop 終止） |
| 補測試 | 單元 9 項（`turn_interrupt/tests.rs`）、黑箱 5 項（`tests/sa118_interrupt.rs`，實際 `ommd --print` 二進位＋掛住的 stub 端點） |

附帶：`oh-my-moda-ui/src/stdin_gate.rs` 讓 turn 內 y/n 提示（權限、worktree、plan mode）與 Esc 監看共用 stdin，監看器讀到的非 Esc 位元組保留為下一行輸入（`line_input::read_raw_line_with_pending`）。超標檔 `loop_.rs`／`interactive.rs`／`default.rs::run` 只做同行數替換，module_lint `MODULE-LINT OK 383`。`ommd hooks` 補 payload 範例與各來源觸發方式（AC-109-06）。

## 驗收條件對應
- AC-109-01：pty 實測互動模式按 Esc → hook payload `{"source":{"channel":"keyboard","type":"person"},...}`，畫面 `Interrupted · by user (keyboard)` 後回提示列、`/exit` 正常；黑箱 `sigint_fires_person_hook`
- AC-109-02：黑箱 `stop_from_other_session_fires_session_hook`（`OMMD_SESSION_ID=requester-session ommd stop <id>` → `source_session:"requester-session"`）
- AC-109-03：黑箱 `timeout_interrupt_fires_system_hook_and_kills_tool`（`OMMD_TURN_TIMEOUT_SECS=1` → `reason:"timeout"`）
- AC-109-04：黑箱／單元 `completed_turn_does_not_fire_hook`（hook 未執行、無殘留登記檔）
- AC-109-05：同 AC-03 測試，hook `exit 1` → stderr `Interrupt hook failed`，turn 仍中斷，進行中的 `sleep 3 && touch marker` 被終止（marker 不出現）
- AC-109-06：`ommd hooks` 列出 Interrupt、payload 範例與 person/session/system 語義

qa 重驗建議（herdr pane＋stub 端點）：設定 Interrupt hook `cat > /tmp/x.json`，送 prompt 後 `herdr agent send-keys <pane> esc`（person）；另一 pane `ommd stop <id>`（id 見 `~/.moda/interrupts/*.running`）；`OMMD_TURN_TIMEOUT_SECS=2 ommd`（system）。

## 未做（範圍外）
- 已排隊未開始的工作取消（AC-04 後半）：ommd 無 turn 佇列，無此路徑可觸發。
- 開放問題（CC 實際 payload 欄位名、與 Stop 的順序、/usage 限制原因分類）屬 PM／SA 待決，沿用既有穩定自訂欄位。

## 測試
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：103 個 suite，1474 passed、1 failed（`commands::plugin::install::tests::install_command_timed_out_sets_command_failed`，全量負載下的時序抖動，與本改動無關；單跑 ok，`cargo test -p oh-my-moda-cli --bin ommd` 重跑 `240 passed; 0 failed`）
- 本機 clippy 受 cargo-gate 阻擋（CARGO-GATE BLOCK clippy），以 CI 為準

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #480 3a81a6095e01d5d2dae5ae5b51211858290049fb（pr_merge.py）
