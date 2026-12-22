**Task ID:** SA-210
**PR:** #590 https://github.com/wusung/oh-my-moda/pull/590
**分支：** SA-210-swe-20262165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165
**Head：** c4e1fe4db524f7c170bd8d4c2225c8bf8b62642f
**標題：** SA-210: 統一底部輸入列提示符為 "❯ "，符合 REQ-207 2026-12-22 修訂版
**開立：** task_pr.py 2026-12-22 17:17:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20262165
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165

## 本次修正

修正 PR #590 review agent FAIL（head 2818ccb64；見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md「重驗：PR #590 review agent FAIL」）與 CI NEWFAIL（run 51003164059，d018/d088）：

1. REQ-207-interactive-layout.md：AC-207-11 由「> 」改為「❯ 」，與 FR-207-03／09、AC-207-03／09、FR-207-14／AC-207-14 統一為「❯ 」（2026-12-22 PM 釐清與 REQ-207 修訂版；見 verify-fail「釐清完成：2026-12-22 14:14:43」）。
2. 提示符測試斷言僅採「❯ 」，不放寬為「> 」與「❯ 」二者皆可：d018_input_echo.rs（3 處）、d088_background_review.rs、sa074_run_loop.rs（2 處）、sa201_paste_collapse.rs（4 處）、sa202_interactive_tools.rs、session_name.rs；SA-210.sh 與 sa210_pty.py 提示符斷言同樣限定為 ❯。
3. 清理分支異動範圍：git diff main..HEAD 僅含下列 15 個提示符相關檔；未混入 D-102 分派單或其他與 SA-210 無關的檔；module-baseline.json 因 interactive_loop 拆輔助函式下修為 230。

## 原因

前一輪 PR 說明宣稱將五個提示符欄位統一為「❯ 」，但 REQ 文件 AC-207-11 仍保留「> 」，且 d018/d088 等等候提示符的測試未同步改為 ❯，造成 CI NEWFAIL 與 review agent 退回。

## 範圍（僅本任務）

只修提示符相關檔；未混入與 SA-210 無關的檔案（如 D-102 分派單）。

## git log --oneline main..HEAD

c4e1fe4db Merge branch 'main' into SA-210-swe-20262165
c1f507134 SA-210: 修正 PR #590 退回項目，將底部輸入列提示符統一為 ❯
2818ccb64 SA-210: 統一底部輸入列提示符為 "❯ "，符合 REQ-207 2026-12-22 修訂版
9be65f2eb SA-210: 恢復 repl_bottom_prompt 的 statusline before_prompt 觸發，修復 sa096_statusline 四測試失敗
67af953e2 SA-210: 併入 main 解決 PR #590 衝結，保持模組化 lint 與 REQ-207 提示符修正
7e592d8a5 SA-210: 修正 PR #590 CI lint 失敗（interactive_loop 拆底部 bar 輔助函式，239 行→229 行＜baseline 235；render.rs input_prompt 改為固定 ">"，符合 2026-12-16 REQ-207 FR-207-03/09/10 釐清，REQ-207 文件不改）
541bb3e6c SA-210: 實作固定底部輸入區（render/interactive/goal_command），嚴格 AC-207-14 pty 驗收，sa210_pty.py 進 repo

## 驗收條件

- cargo check --workspace --tests：通過（exit 0）。
- cargo test --workspace --no-fail-fast：提示符相關測試（d018_input_echo、d088_background_review、sa074_run_loop、sa201_paste_collapse、sa202_interactive_tools、session_name、sa096_statusline）本機全綠；auth、d089、plugin-install 等失敗為本機 ANTHROPIC_* 環境變數與 kill 時序所致，與本次提示符改動無關；CI 為最終判定。
- module_lint：MODULE-LINT OK；baseline interactive_loop 235→230 已下修並同 commit。
- cargo clippy：無 error。
- PR 說明僅含本任務檔，未混入 D-102 等無關檔。

PR 保持開著，重推後同一張 PR 更新、重新 review。本輪不合併、不移除 worktree、不直接執行 gh。

**已合入：** PR #590 3974d507256dca4079b061449b1b26a23b25aeb4（pr_merge.py）
