**Task ID:** D-154
**PR:** #1086 https://github.com/wusung/oh-my-moda/pull/1086
**分支：** D-154-swe-20262760
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-20262760
**Head：** ae6854183bb011f5001c32e11072e9f278711a93
**標題：** D-154: 互動模式不再誤印 auto 權限模式說明
**開立：** task_pr.py 2026-12-31 16:28:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-154
分支: D-154-swe-20262760
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-20262760
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-154-swe-20262760.md

git log --oneline main..HEAD:
ae6854183 Merge branch 'main' into D-154-swe-20262760
d40355bcf D-154: 測試補齊旗標與設定的組合，並確認回覆與下載檔案
1bd19d333 D-154: 記錄 commit hash 於 swe 筆記
e14386897 D-154: 互動模式不再因 defaultMode=auto 誤印 auto 說明

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/setup.rs：load_settings() 移除 auto_mode_classifier_notice（連同註解）；說明只由 apply_mode_with_notice 印出，它在旗標與閘門套用後才判斷。
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：--file 分支（約第 73 行）改用 load_cli_settings(&args, args.permission_prompts)；SlashCommandHandler 建構（約第 147 行）改傳主設定副本 (*settings).clone()，不再重複載入。SlashCommandHandler::new 簽章不動，檔案未增加行數。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d154_auto_notice.rs：新增整合測試（互動 5 組合 + --file 2 變體 + -p 2 變體），檔案第一段 #![cfg(target_os = "linux")]，已在 C/tests/it/main.rs 依字母序登記。
- docs/notes/swe/D-154.md：swe 筆記（做法、load_settings() 其餘呼叫端分類、測試結果）。

其餘 load_settings() 呼叫端（commands/agent_prompt、forward_subagent、session、plugin/install、plugin/mod build_plugin_agent、subagent、setup_token、ultrareview）：皆屬「不用改」——模式已改成 DontAsk 或不執行工具，不會印說明。

驗收條件（Lead 設計）：
| settings defaultMode | 旗標 | 說明次數 | 結果 |
|---|---|---|---|
| auto | --permission-mode bypassPermissions | 0 | PASS |
| bypassPermissions | default | 0 | PASS |
| default | --permission-mode bypassPermissions | 0 | PASS |
| auto | 無 | 1 | PASS |
| default | --permission-mode auto | 1 | PASS |
| auto | 無 + --file | 1 | PASS |
| auto | --permission-mode bypassPermissions + --file | 0 | PASS |
-p：
| settings auto | 無 | 1 | PASS |
| settings auto | --permission-mode bypassPermissions | 0 | PASS |

迴歸：cargo test -p oh-my-moda-cli --test it d154_ 9/9 PASS；d057_ 5/5 PASS；d214_ 8/8 PASS。
python3 -I scripts/py/module_lint.py -> MODULE-LINT OK（未調高基準，未新增違規）。
TASKPR OPEN
