**Task ID:** SA-440
**PR:** #1230 https://github.com/wusung/oh-my-moda/pull/1230
**分支：** SA-440-swe-20263029
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029
**Head：** a335969d946adc9501694a36ea00a0597b4102b7
**標題：** SA-440: 詢問期間目標被換成連結時拒絕寫入
**開立：** task_pr.py 2027-01-02 07:16:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-440
分支：SA-440-swe-20263029
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029（cwd oh-my-moda 子目錄）
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-swe-20263029.md
Head：080dd9d47a（相對 main 僅本任務 commit）

本次修正（PR 檢查沒過，修正後重推）：
- CI lint 失敗（job=lint）：oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs::process_tool_call 為 107 行，超過 module_lint.py FN_MAX=100。將判定後記 pin 的邏輯抽出 `record_write_pin` 子函式，process_tool_call 變為 99 行；不改行為。
- docs/notes/swe/SA-440.md 補 2027-01-02 swe-20263043 節（結果／根因／教訓）。

`git log --oneline main..HEAD`：
080dd9d47a SA-440: 抽出 record_write_pin 使 process_tool_call 符合 100 行上限
d0bf156ffc fix: SA-440 parent_dir test remove_dir on non-empty dir
d652d31339 fix: SA-440 integration test model path relative to proj cwd
b7f91a9fc1 fix: SA-440 integration test paths under proj cwd
1816af3004 fix: SA-440 integration test missing std::io import
e69d7236cf fix: SA-440 integration test hard_link helper signature
850a20e6ea fix: SA-440 integration test compilation errors
79de83f51a fix: raw string delimitation in SA-440 integration test
1f9d0b6deb fix: runner raw string delimitation error in turn_interrupt tests
b5a14973bc SA-440: 詢問期間寫入目標被換成連結時拒絕（PR 1）

驗收條件（REQ-250 5.3.1 / FR-250-03-10～12 / AC-250-03-10～13）：
- write/edit/NotebookEdit 在核准後、寫入前重新解析並比對 pin；目標被換成連結（含 hard link）或父目錄變成連結 → 拒絕（一般工具錯誤）。
- NotebookEdit 比照 Write；hard link 拒；replace_all 套用到新內容時結果附 note。
- 詢問時無法解析則寫入拒絕；不涵蓋計畫檔、memory、Bash、MCP；D-375 原地寫入不可當防線。
- quick_test.py test oh-my-moda-cli sa440_：QUICK PASS 且項數 > 0（GitHub run 53214412477：8 passed，0 failed）。
- oh-my-moda-config --lib pinned 單元測試：QUICK PASS 且項數 > 0（GitHub run 53214679892：7 passed，0 failed）。
- module_lint：MODULE-LINT OK（唯一原違規已修正，行為未變）。

殘留限制（保留）：開檔後父目錄被搬走會跟著寫；換成另一真實目錄照寫；外部行程原地改內容 PR1 擋不完（留待 PR2 做內容比對）。不涵蓋計畫檔、memory、Bash、MCP。

純功能實作，無大量刪除、無純文件任務標記。
