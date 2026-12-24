**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** baef5d32dfc220a5be73ce5f4317eba3c055ed36
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 06:34:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 內容
- D-284（退回修正）：`environment_injection::capture_environment()` 改讀 `exec_cwd::current()`。子代理進入 worktree 後，系統提示的環境區塊（cwd、git branch、dirty）指向該 worktree；主 session 不受影響。
- 原因：review agent FAIL（環境區塊仍讀行程目錄，`environment_injection.rs:67`）。前一輪改用 exec_cwd 時只改了 Bash、判定、statusline，未掃描全部讀取點。
- 新增測試：`environment_injection::tests::capture_follows_execution_unit_directory`（於 `exec_cwd::scope` 內設定單元目錄，斷言 cwd、branch、dirty 指向該目錄，行程目錄不變）。

## 未做項目（逐條說明）
- 退回檔所列項目僅此一條，已實作。
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR，不實作。
- 其他仍讀行程目錄的每回合系統提示來源 `code_conventions/prompt.rs:141`（`system_prompt_segment`）：同類問題，但不在退回檔範圍，本 PR 不修；需另開任務處理。

## 本地驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：4561 passed；2 failed（`d258_secret_echo::commands::a_terminating_signal_restores_the_terminal`、`sa314_bash_output::unsaved_session_uses_a_private_directory_that_is_removed`，皆為 PTY 逾時，負載下失敗）。兩項單獨重跑皆通過。
- `environment_injection` 單元測試 9／9 通過。

## 驗收
- SA-213 重跑（PTY 與 stub）：#1t、#2、#2t、#3、#4、#5、#6、#8、#9、#10、#11、#11t、#12 PASS（沿用前次結果，本次未重跑）。#7a／#7b 仍 FAIL（屬 SA-189）。
- `-p` 探針：子代理進入 worktree 後，主 session `pwd` 仍為專案目錄（沿用前次結果）。

## 提交
- baef5d32d D-284: 環境區塊的 cwd／branch／dirty 改讀執行單元目錄（本次修正＋swe 筆記）
- 243916fe9、748663283、293903f52、899cdbddd（前次 D-284／D-285 內容）

## Changelog 建議
- 修正：子代理進入 worktree 後，系統提示的環境區塊（cwd、branch）指向該 worktree，不再指向專案根目錄。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
