**Task ID:** D-156
**PR:** #648 https://github.com/wusung/oh-my-moda/pull/648
**分支：** D-156-swe-20262258
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-156-swe-20262258
**Head：** 00ea0f637c220fe1f94d57911b768cd262a261f6
**標題：** D-156: 第二次 Ctrl+C 一律以 SIGINT 結束
**開立：** task_pr.py 2026-12-23 05:20:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-156
**分支：** D-156-swe-20262258
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-156-swe-20262258
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-156-swe-20262268.md（前一輪：D-156-swe-20262258.md）

## 問題
`ommd -p` 執行 Interrupt hook 時再按一次 Ctrl+C，有時會以結束碼 1 離開，而不是被 SIGINT 結束。`second_sigint_ends_process_and_kills_interrupt_hook` 因此讓不相關的 PR 失敗。

## 成因
屬產品問題，與負載無關：
- **啟動時 SIGINT 已被忽略**（這次的偶發失敗）：非互動 shell 的 `cmd &` 會讓子程序繼承忽略 SIGINT。`ommd` 還原成原處置再 `raise`，沒有作用。
- **清理 turn 時到達的訊號**：被第二次安裝處理函式時清掉。
- **hook 剛完成時到達的訊號**：沒有人取出。

## 修正
- 訊號從 turn 開始接管到 hook 結束，中間不還原；還原後再檢查一次未取出的訊號。
- 重送訊號時，若處置是忽略，先改回預設。
- SIGTERM 比照處理。hook 子程序樹仍先終止，行程才結束。

## 不變的行為
- 第一次 Ctrl+C 的流程與結束碼、提示列上的 Ctrl+C、正常完成的回合。
- 中斷流程開始前的重複訊號仍算一次，因為 `timeout` 會對行程與群組各送一次。

## 本次重推
- 上次 CI（run 51147325369）失敗是測試編譯失敗，來自 main：SA-180 改了 `classifier_gate_inner` 的簽名，D-125 的測試仍用舊寫法。main 已由 #649 修好。
- 本次併入 main（無衝突）並新增筆記 `docs/notes/swe/D-156.md`，沒有再改本任務的程式碼。

## 測試（併入 main 後）
- `cargo check --workspace --tests` 通過；`module_lint` OK。
- `cargo test --workspace --no-fail-fast`：2338 passed、**1 failed**、5 ignored。失敗的是 `run_install_commands_aggregates_any_failure`，屬 D-129（mcp 測試切換工作目錄，干擾 plugin install 測試），本 PR 沒有改到相關檔案，不在此修。
  - 只跑 plugin install：20 輪 0 失敗；與 mcp 測試同跑：40 輪 5 失敗。
  - `ommd` 單元測試整組重跑 3 次：每次 340 passed、0 failed。
  - CI 用 nextest，每個測試獨立行程，不受影響。

## 驗收條件
1. 有修正前必定失敗、修正後必定通過的測試，不依賴負載：`second_sigint_ends_process_when_sigint_was_ignored_at_start`、`signal_during_turn_cleanup_ends_process`、`signal_as_hook_finishes_ends_process`。
2. 原測試同時 8 份執行，前景 100 次、以 `&` 啟動 100 次，都是 0 失敗（第一輪的結果，併入 main 後未重跑這 200 次）。
3. `sa118_interrupt`、`turn_interrupt` 既有測試全部通過。
4. 第二次訊號為 SIGTERM 有對應測試：`second_sigterm_ends_process_and_kills_interrupt_hook`。

## Commits
```
00ea0f637 D-156: 併入已修好的 main 重跑 CI，補第二輪筆記
3693131a3 Merge branch 'main' into D-156-swe-20262258
4f7e57fa9 D-156: 第二次 Ctrl+C 一律以 SIGINT 結束
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #648 931d31fcacb623908749c29895c1abc91734d459（pr_merge.py）
