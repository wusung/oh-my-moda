**Task ID:** D-206
**PR:** #1094 https://github.com/wusung/oh-my-moda/pull/1094
**分支：** D-206-swe-20262769
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-206-swe-20262769
**Head：** b0aafb137a1360267f9807dc54c75e4eb0887bfb
**標題：** 終端標題濾除控制字元（D-206）
**開立：** task_pr.py 2026-12-31 18:26:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-206
分支: D-206-swe-20262769
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-206-swe-20262769
派工單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/D-206-swe-20262769.md

git log --oneline main..HEAD:
b11025979 D-206: 終端標題濾除控制字元

改了哪些檔與原因:
- crates/oh-my-moda-config/src/terminal_chars.rs：新增 without_hidden 過濾函式（供 D-206 與 SA-115 /rename 共用）
- crates/oh-my-moda-config/src/terminal_chars/tests.rs：without_hidden 單元測試（ESC/BEL/ST/C1/零寬字元/換行→空白，中文不變，全控制字元得空串）
- crates/oh-my-moda-cli/src/terminal_title.rs（新檔）：唯一終端標題輸出 set(name)，內部呼叫 without_hidden，結果為空則不變
- crates/oh-my-moda-cli/src/lib.rs：依字母序登記 pub mod terminal_title;
- crates/oh-my-moda-cli/src/app.rs：apply_name_and_pr（--name 路徑）改用 terminal_title::set，刪除 print! + flush
- crates/oh-my-moda-cli/src/session_helpers.rs：apply_session_name（互動 --name 路徑）改用 terminal_title::set，刪除 print! + flush
- crates/oh-my-moda-cli/src/interactive/session_switch.rs：show_title（/clear、/resume 切換路徑）改用 terminal_title::set，保留 render::interactive() 判斷，刪除 print! + flush 與 use std::io::Write
- crates/oh-my-moda-cli/tests/it/d206_terminal_title.rs（新檔）：--name、/clear done、/resume 選單三條路徑的端到端測試，斷言 tui.raw() 含過濾後標題且不含 \x1b[97;98H、\u{9b}；中文對照
- crates/oh-my-moda-cli/tests/it/main.rs：登記 mod d206_terminal_title;
- docs/notes/swe/D-206.md（新檔）：做法與測試結果（worktree 根目錄 docs/）
- docs/usage.md：補一句「名稱中的控制字元與看不見的字元會換成空白」

驗收條件:
- ESC、BEL、ST、C1 各一例：標題與畫面不殘留原樣序列（d206 e2e 斷言 tui.raw() 不含 \x1b[97;98H、\u{9b}）
- 中文名稱：標題逐字相同（對照測試通過）
- 三條路徑各測一次：--name、/clear done、/resume 選單皆通過
- 會話紀錄裡存的名稱未改（SA-115 範圍）
- module_lint MODULE-LINT OK，baseline 未調高
- check oh-my-moda-config、check oh-my-moda-cli 通過
- test oh-my-moda-config --lib terminal_chars：4 passed（GitHub QUICK PASS）
- test oh-my-moda-cli d206_：4 passed（GitHub QUICK PASS）
- test oh-my-moda-cli d195_：10 passed（GitHub QUICK PASS，迴歸）
- test oh-my-moda-cli session_name：9 passed（GitHub QUICK PASS，迴歸）

TASKPR OPEN
