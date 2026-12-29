**Task ID:** D-186
**PR:** #986 https://github.com/wusung/oh-my-moda/pull/986
**分支：** D-186-swe-20262627
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-20262627
**Head：** cc6e3542163fac9a691bf415c4c945c87cce3e63
**標題：** D-186: 過濾外部文字的終端控制字元
**開立：** task_pr.py 2026-12-29 23:56:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-186（安全：外部文字中的終端控制字元會原樣印到終端）
分支：D-186-swe-20262627
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-20262627
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-186-swe-20262627.md

## git log --oneline main..HEAD
cc6e35421 D-186: 斜線命令測試補上技能路徑設定
818795c61 D-186: 還原過期交接單 D-186-swe-ommd.md（不納入本單改動）
7fe095d02 D-186: 過濾外部文字的終端控制字元
d667eb7e2 D-186: 端點錯誤、session logs 與 critique 輸出過濾終端控制字元（試跑，部分範圍）

## 改了哪些檔與原因
產品碼（過濾外部文字的終端控制字元，僅終端顯示時過濾，導向檔案與 JSON 原文不變；ommd 自己的顏色在過濾後加上）：
- oh-my-moda/crates/oh-my-moda-cli/src/app.rs：端點錯誤、--list-models 模型名稱顯示
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：斜線命令輸出與錯誤（預設整段過濾，豁免 /clear /new /reset /context）、模型名稱清單與切換訊息
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/slash_output.rs：新檔，斜線命令輸出過濾
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/turn_error.rs：回合錯誤輸出 for_stderr
- oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs：stdin 讀取錯誤 stderr
- oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_failure.rs：端點錯誤文字輸出（JSON 分支不變）
- oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_code_review.rs：代碼審查輸出
- oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_compact.rs：緊湊輸出
- oh-my-moda/crates/oh-my-moda-cli/src/commands/session/logs.rs：session logs stdout/stderr
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs：critique 回覆 stdout
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/get.rs：MCP 伺服器錯誤訊息
- oh-my-moda/crates/oh-my-moda-cli/src/session_agent.rs：session agent 錯誤
- oh-my-moda/crates/oh-my-moda-cli/src/setup.rs：setup 錯誤
- oh-my-moda/crates/oh-my-moda-cli/src/setup/model_unset.rs：模型未設定錯誤
- oh-my-moda/crates/oh-my-moda-agent/src/copy_command.rs：/copy 預設寫檔路徑顯示過濾
- oh-my-moda/crates/oh-my-moda-agent/src/copy_command/picker.rs：/copy picker
- docs/usage.md：安全提醒補充 D-186 範圍

測試與說明：
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d186_terminal_controls.rs：新檔，d186_ 開頭 7 項測試（OSC 0、OSC 52、清除畫面、C1，夾帶中文與 emoji；pty 終端與導向檔案兩種情形）
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d181_terminal_text.rs：修正攻擊文字為真實控制字元（原先寫成 \\x1b 送出的是反斜線與字母）
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：登記 d186 模組
- docs/notes/swe/D-186.md：新檔，結果、根因、教訓

## 驗收條件
- quick_test.py check oh-my-moda-agent：QUICK PASS
- quick_test.py check oh-my-moda-cli：QUICK PASS
- quick_test.py test oh-my-moda-cli d186_：7 passed
- quick_test.py test oh-my-moda-cli d181_：10 passed
- quick_test.py test oh-my-moda-cli d213_：7 passed
- quick_test.py test oh-my-moda-cli d224_：2 passed
- quick_test.py test oh-my-moda-cli sa359_mcp_health：11 passed
- quick_test.py test oh-my-moda-agent --lib copy_command：18 passed
- 六組共 55 項測試，0 失敗，D186-TESTS ALL PASS

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #986 df587a9f5bcaef188b5bce6e286004267c7f36d3（pr_merge.py）
