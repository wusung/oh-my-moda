**Task ID:** SA-210
**PR:** #590 https://github.com/wusung/oh-my-moda/pull/590
**分支：** SA-210-swe-20262165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165
**Head：** 541bb3e6c79afc7e3d17158804e0b0cbfbd6a34b
**標題：** SA-210: fixed bottom input bar
**開立：** task_pr.py 2026-12-22 10:57:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210
**Branch:** SA-210-swe-20262165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262165.md

## 本次修正
SA-210-fixed-bar：實作固定底部輸入區，對齊 Claude Code 行為（由上到下：進度列、全寬分隔線、`❯ ` 輸入列、全寬分隔線、底部列/狀態列），工作中固定在畫面最底部，對話輸出在上方捲動；提示符改為 `❯ `；分隔線寬度等於終端寬度；AC-207-01 改比對 `Welcome to oh my jet!`；AC-207-14 嚴格化為 pty 擷取畫面最後 N 列逐列解析，分隔線寬度等於終端寬度，確認輸入列在最底部。

修改：
- crates/oh-my-moda-cli/src/render.rs：input_prompt() 提示符改為 `❯ `
- crates/oh-my-moda-cli/src/interactive/goal_command.rs：repl_bottom_prompt() 印固定底部區上半（上分隔線＋輸入列）
- crates/oh-my-moda-cli/src/interactive.rs：讀到輸入後補印全寬下分隔線＋底部狀態列
- crates/oh-my-moda-cli/tests/session_name.rs：AC-056-01 斷言接受 `[mysession] ❯ ` 或 `[mysession] > `
- tests/acceptance/SA-210.sh：AC-207-01/09/14 嚴格化

## 驗收證據
- cargo check --workspace --tests：通過（worktree）
- cargo test -p oh-my-moda-cli --test d018_input_echo：ok. 4 passed; 0 failed
- cargo test -p oh-my-moda-cli --test session_name：ok. 4 passed; 0 failed
- sa043_permission_prompts：既有失敗（7 failed），非本次引入（git stash 證明），CI 為最終判定
- pty 擷取畫面顯示：Welcome to oh my jet! + Suggestions + 全寬分隔線 + `> ` 輸入列

Co-Authored-By: Claude Code <noreply@anthropic.com>
