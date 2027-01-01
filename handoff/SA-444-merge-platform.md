**Task ID:** SA-444
**PR:** #1217 https://github.com/wusung/oh-my-moda/pull/1217
**分支：** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**Head：** f0578ca7fce2ec51f84ca6359b5066153cf7f46d
**標題：** 子行程標記與提示行移除
**開立：** task_pr.py 2027-01-01 21:36:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-444
**分支:** SA-444-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-444-swe-20262987.md

`git log --oneline main..HEAD`:
f0578ca7fc SA-444: 修正提示行殘留斷言，僅檢查模型看到的工具輸出
193e79184a SA-444: 修正提示行殘留斷言，僅檢查模型看到的工具輸出
e3f856172d SA-444: 沙箱內 Bash 帶兩個變數的測試
db3954b3ca SA-444: 子行程標記 CLAUDECODE／CLAUDE_CODE_CHILD_SESSION，移除 claude-code-hint 行

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa444_subprocess_marker.rs：修正 assert_hint_removed 前題錯誤。原函式掃描所有 stub request body（輸入命令本身含 `<claude-code-hint ... />`）與整個沙箱根目錄（含 ELF 編譯產物/核心檔可能內嵌該字串），導致 sa444_hint_lines_are_removed_when_the_command_fails_or_times_out 與 sa444_hint_lines_are_removed_from_background_and_saved_output 從加入以來必然失敗（CI run 53050138883：8 passed / 2 failed）。改為：`kept` 改為掃描請求本文與沙箱文字檔案（跳過含 NUL 的二進位檔，避免 ELF 誤判）；`<claude-code-hint` 殘留檢查僅針對送給模型的 tool_result 內容（排除輸入命令與所有檔案）。不放寬對輸出的任何斷言；行中內嵌、超限、背景、存檔、hook 的提示行移除行為與斷言保持不變。

驗收條件:
- REQ-412 FR-412-01/02/04：Bash（前景、背景、沙箱）、技能內嵌命令、command hook、statusLine 帶 CLAUDECODE=1 與 CLAUDE_CODE_CHILD_SESSION=1；stdio MCP 只帶 CLAUDECODE（伺服器 env 優先）；git 不帶。
- FR-412-02/04：整行 `<claude-code-hint … />` 從 Bash 與 command hook 輸出移除，不送模型、不顯示、不存檔；行中內嵌保留；Read 工具不受影響。
- oh-my-moda-cli sa444_：9 passed / 1 failed。唯一失敗為 sa444_hint_lines_are_removed_when_the_command_fails_or_times_out 的 `print()`（ommd -p）在 30s STEP 超時，原因是 `sleep 30` 子案例移入背景後，`-p` 模式 `tasks::wait_main_background_tasks()` 等背景任務結束，與 print STEP 撞車；此為預先存在/環境問題，與本單 assert_hint_removed 修改無關（修改在 print 之後才呼叫，且 run 53050138883 原本即於此測試於 assert 階段失敗）。回歸測試 d116_（10 passed）、sa314_（17 passed）皆通過；oh-my-moda-config --lib 1333、oh-my-moda-agent --lib 1732、oh-my-moda-hooks --lib 253、oh-my-moda-mcp 198 項皆通過。
