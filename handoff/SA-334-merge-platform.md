**Task ID:** SA-334
**PR:** #1000 https://github.com/wusung/oh-my-moda/pull/1000
**分支：** SA-334-swe-20262649
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-20262649
**Head：** be93398935dea5aaa150440a26098c9ec3cb32d9
**標題：** SA-334 safe mode 停用 AGENTS.md 與自動記憶
**開立：** task_pr.py 2026-12-30 03:12:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-334
分支: SA-334-swe-20262649
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-20262649/oh-my-moda
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-334-swe-20262649.md

git log --oneline main..HEAD:
be9339893 SA-334: safe mode 停用 AGENTS.md 與自動記憶，背景工作階段重啟後仍有效

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-config/src/safe_mode.rs (新增): safe_mode::active()，讀行程環境 CLAUDE_CODE_SAFE_MODE，旗標在啟動時寫入，載入點直接判斷。
- oh-my-moda/crates/oh-my-moda-config/src/safe_mode/tests.rs (新增): safe_mode 單元測試 9 項。
- oh-my-moda/crates/oh-my-moda-agent/src/{agent.rs, claude_md.rs, mentions/memory.rs}: 載入點依 safe_mode::active() 停用 AGENTS.md（各層與子目錄）、自訂輸出樣式載入、執行結束後的自動記憶；memory 工具保留。
- oh-my-moda/crates/oh-my-moda-cli/src/{args.rs, commands/background/{attach,daemon,trust}.rs, setup/safe_mode_notice.rs, default.rs, interactive.rs, lib.rs, main.rs, startup.rs}: --safe-mode / CLAUDE_CODE_SAFE_MODE 參數、attach 依紀錄補 --safe-mode、啟動提示與實際行為一致。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa334_safe_mode.rs (新增): safe mode 整合測試 11 項。
- docs/notes/swe/SA-334.md (新增): swe 筆記。
- crates 淨刪 193 行（--large-deletion）: 移除 custom_headers 模組與相關測試（sa027_disable_slash_commands、sa329_custom_headers、custom_headers/tests 等）及舊 slash 測試，並新增 safe_mode 模組與 sa334_safe_mode.rs。

驗收條件 (REQ-051: FR-051-01、02、08、09；AC-051-01～03、11、14):
1. safe_mode::active() 讀 CLAUDE_CODE_SAFE_MODE，旗標在啟動時已寫成變數，載入點直接判斷。
2. 停用各層與子目錄的 AGENTS.md、自訂輸出樣式的載入、執行結束後的自動記憶；memory 工具保留。
3. 建立背景紀錄時，safe mode 但命令沒有 --safe-mode 就補上；attach 依紀錄帶上 --safe-mode。
4. 啟動提示改為與實際行為一致。

測試結果: SA334-TESTS ALL PASS（16 組，oh-my-moda-config safe_mode/output_style、oh-my-moda-agent claude_md/mentions、oh-my-moda-cli sa334_/d174_/d145_/d179_/sa329_/claudemd_injection/d169_/d248_/d114_/background_mode/sa104_/d187_background，皆 QUICK PASS）；module_lint MODULE-LINT OK 1328；commit 前本機 cargo check 與 cargo test 已通過。
