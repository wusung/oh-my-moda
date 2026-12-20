**Task ID:** SA-210
**PR:** #489 https://github.com/wusung/oh-my-moda/pull/489
**分支：** SA-210-swe-20261952
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952
**Head：** f511807a4750f94ae8696222a4243f3e192718dc
**標題：** Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串
**開立：** task_pr.py 2026-12-20 13:08:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210（Redo）
**分支：** SA-210-swe-20261952
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20261952.md
**REQ：** docs/requirements/sa/REQ-207-interactive-layout.md

```
c829171fd SA-210: Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串

49a93ab3a SA-210: merge main 解衝突（module-baseline.json loop_.rs 取合併後實際值 1263）
```

## 逐條對應退回原因（docs/acceptance/SA-210.md 最後一次重驗，ommd @ 78bf1e5c）

| # | 退回原文 | 根因 | 修正 |
|---|---|---|---|
| 2 | 未見助手回應／`● ` 標記（互動模式下模型呼叫迴路未產生回應） | 互動模式寫死模型 `moda`；D-056（76ff50c10，已在 main）修正，但不在 78bf1e5c | 本 PR 不再改；d023 pty 測試輸出可見 `● SPIN_DONE`，待以含 D-056 的版本重驗 |
| 5 | 未見 `✻ Thinking…` 進度指示 | 原始碼無此格式，只有 REQ-200 的 `⠋ Thinking (3s)` | 新檔 `agent/src/thinking_status.rs`：`✻ Thinking… (<5s／2m 5s> · ↓ <2.1k> tokens)`，自使用者回合起算、累計本回合 output tokens，回應到達即清除 |
| 6 | 未見 `Completed in` 耗時摘要 | 未實作 | 回合成功後印 `Completed in <時間>`（TTY 才印） |
| 11 | 未見工作中進度與輸入框持續顯示 | 同 #5（腳本檢查 `✻ Thinking…`＋`> ` 提示列） | 同 #5 |

**額外（防回歸）：** SA-203（bb9c47f88）把底部列改為 `⏵⏵ esc to interrupt N agents (Shift+Tab not supported)`，會讓 12-17 已 ✅ 的 AC-207-04 與 `scripts/lib-roles.sh:94` 閒置判定失效。還原為 FR-207-04 字面 `⏵⏵ (shift+tab to cycle) esc to interrupt N agents`；AC-203-07 依 REQ-203 以 docs 滿足（docs/usage.md 已同步）。

## 未做項目與原因
- **AC-207-01 字面「Welcome to Claude Code!」**：與 REQ-249 FR-249-02（不得顯示該字串）及 REBRAND-oh-my-jet 衝突，現為「Welcome to oh my jet!」。屬需求衝突，請 PM／SA 更新 REQ-207 AC-207-01，本 PR 不改。
- **`↓` token 數**：模型呼叫非串流，等待中只能顯示本回合已完成的 generation output tokens（第一輪為 `0.0k`），多輪工具回合會累加。
- #3、#7、#8、#12～#15 為 ⏭ 項，非本輪退回項目，未改。

## 驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：passed=1518 failed=2；兩項為 d018_input_echo（20s 逾時，全量並行負載），單獨重跑兩次 `test result: ok. 4 passed; 0 failed`，且同改動第一次全量跑時通過
- `cargo test -p oh-my-moda-cli --test d023_interactive_tool_rendering`：`test result: ok. 10 passed; 0 failed`（ac200_04 pty 輸出含 `✻ Thinking… (0s · ↓ 0.0k tokens)`、`● SPIN_DONE`、`Completed in 2s`）
- module_lint OK（loop_.rs 基準下修）；cargo clippy 無 error
- 沙盒 pty 實測（debug 執行檔）：`> reply with exactly: PONG` 輸入緊接提示符、`✻ Thinking… (0s · ↓ 0.0k tokens)`、底部列 `⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents`；本 shell 無端點憑證，真實回應以 mock pty 測試為證

## 驗收條件
AC-207-02／05／06／11（REQ-207），並確認 AC-207-04 維持 ✅。

## 本輪（swe-20261968）：PR #489 與 main 衝突修正
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head c829171f）」。
- 做法：`git merge main`（未 rebase）。唯一衝突是 `oh-my-moda-cli/src/interactive.rs::handle_input_line`：main（SA-118）改呼叫可中斷的 `goal_loop::run_turn(..)`，本分支在同一處加 `thinking_status::begin_turn()` 與 `ok` 旗標。解法：保留 `begin_turn()` → `goal_loop::run_turn(..)` → `ok` 判斷 → `print_completed()`，SA-118 的中斷功能不回退。
- 驗證：`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1572 failed=0；`module_lint.py` `MODULE-LINT OK 410`。

## 本輪（swe-20261976）：PR #489 與 main 衝突修正（第二次）
- 退回原因：SA-210-verify-fail.md「重驗：PR #489 與 main 衝突（head 7543fc5e）」。
- 做法：`git merge main`（main @ 9664f6685，未 rebase）。唯一衝突是 `scripts/module-baseline.json` 的 `loop_.rs` 檔案行數（HEAD 1263／main 1269）；合併後實際 `wc -l` 為 1263（本分支以 `thinking_status` 取代 Spinner 少 6 行），取 1263（下修，符合「只能下修」）。程式碼檔無衝突。
- 驗證：`module_lint.py` `MODULE-LINT OK 414`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1587 failed=0。

## 本輪追加：推進器再報 PR #489 衝突（head 7543fc5e）
- 推進器通知的是舊 head 7543fc5e；遠端已是 49a93ab3a。main 之後又前進到 b2bde2a62，再 `git merge main`（f511807a4）：沒有衝突，main 只帶進 handoff/docs，`oh-my-moda/` 與 `scripts/` 和 49a93ab3a 完全相同。
- 驗證：`module_lint.py` `MODULE-LINT OK 414`；`cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` passed=1587 failed=0。


🤖 Generated with [Claude Code](https://claude.com/claude-code)
