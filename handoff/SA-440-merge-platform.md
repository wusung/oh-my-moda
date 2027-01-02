**Task ID:** SA-440
**PR:** #1230 https://github.com/wusung/oh-my-moda/pull/1230
**分支：** SA-440-swe-20263029
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029
**Head：** cb84feedc1cccad24d83605a1cc00682f6088bcd
**標題：** SA-440: 新檔於符號連結位置不記 pin，避免誤放行
**開立：** task_pr.py 2027-01-02 09:40:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-440
分支：SA-440-swe-20263029
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029（cwd oh-my-moda 子目錄）
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-swe-20263048.md

本次修正（PR #1230 CI 再度失敗，修正後重推同一張 PR）：
- sa440_target_swap::new_file_at_symlink_location_is_refused 失敗：新檔位置已是連結（proj/new.txt → proj/external.txt），寫入經 symlink 穿透寫到 external.txt，未被拒絕。
- 根因：record_write_pin 會為路徑本身是連結的寫入目標記下目標 inode 作 pin，導致 pinned_check pin 比對命中而放行；與 d134 內部連結寫入在 pin 層無法區分。
- 修正：record_write_pin 對連結目標為絕對路徑的寫入目標不記 pin，使其落入 pinned_check「新檔於 symlink 位置」拒絕路徑；相對連結照常記 pin，d134 內部連結寫入不回歸。
- 併同文件筆記 SA-440.md 補本輪結果／根因／教訓。

git log --oneline main..HEAD：
cb84feedc1 SA-440: 新檔於符號連結位置不記 pin，避免誤放行（sa440 new_file_at_symlink_location）
ddc1b1be84 SA-440: pin 比對追蹤符號連結至實際檔案，不再誤判合法內部連結
a335969d94 SA-440: 抽出 record_write_pin 使 process_tool_call 符合 100 行上限
d0bf156ffc fix: SA-440 parent_dir test remove_dir on non-empty dir
d652d31339 fix: SA-440 integration test model path relative to proj cwd
b7f91a9fc1 fix: SA-440 integration test paths under proj cwd
1816af3004 fix: SA-440 integration test missing std::io import
e69d7236cf fix: SA-440 integration test hard_link helper signature
850a20e6ea fix: SA-440 integration test compilation errors
79de83f51a fix: raw string delimitation in SA-440 integration test
1f9d0b6deb fix: runner raw string delimitation error in turn_interrupt tests
b5a14973bc SA-440: 詢問期間寫入目標被換成連結時拒絕（PR 1）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs：record_write_pin 對連結目標為絕對路徑的寫入目標不記 pin，避免新檔於 symlink 位置被誤放行。
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/file_gate.rs：pinned_check 傳入 &roots()，並註解更新（與 pinned.rs 同一輪的 roots 參數升級）。
- oh-my-moda/crates/oh-my-moda-config/src/file_update/pinned.rs：pinned_check/pinned_write 增加 roots 參數；新增 is_under_or_self；路徑本身是連結且目標在工作目錄外者拒絕。
- oh-my-moda/crates/oh-my-moda-config/src/file_update/pinned/tests.rs：呼叫改為 4 參數，補 roots_under 輔助。
- docs/notes/swe/SA-440.md：補 2027-01-02 swe-20263048 本輪結果／根因／教訓。

驗收條件（REQ-250 5.3.1 / FR-250-03-10～12 / AC-250-03-10～13）：
- write/edit/NotebookEdit 在核准後、寫入前重新解析並比對 pin；目標被換成連結（含 hard link）或父目錄變成連結 → 拒絕（一般工具錯誤）。
- NotebookEdit 比照 Write；hard link 拒；replace_all 套用到新內容時結果附 note。
- 詢問時無法解析則寫入拒絕；不涵蓋計畫檔、memory、Bash、MCP；D-375 原地寫入不可當防線。
- quick_test.py test oh-my-moda-cli sa440_：QUICK PASS 且項數 > 0（GitHub run 53230243248：8 passed，0 failed）。
- oh-my-moda-config --lib pinned 單元測試：QUICK PASS 且項數 > 0（GitHub run 53230484513：7 passed，0 failed）。
- module_lint：MODULE-LINT OK（process_tool_call 99 行 ≤ 100；本次 commit 未新增違規）。

本次僅修 SA-440 本身的問題；不觸碰「屬其他任務／阻塞於其他 REQ」條件。
