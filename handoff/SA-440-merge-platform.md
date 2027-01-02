**Task ID:** SA-440
**PR:** #1230 https://github.com/wusung/oh-my-moda/pull/1230
**分支：** SA-440-swe-20263029
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029
**Head：** a37b7138d4441ed6918ba6252cfe42e07df1f939
**標題：** SA-440: 新檔於符號連結位置不記 pin，避免誤放行
**開立：** task_pr.py 2027-01-02 10:56:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-440
分支：SA-440-swe-20263029
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029（cwd oh-my-moda 子目錄）
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-swe-20263059.md（PR 檢查沒過，修正後重推同一張 PR）

本次修正（swe-20263059）：修正 d184 回歸。`pinned_check` 僅以 `roots.start`（= proj）判斷連結目標可信度，且無 pin 的連結一律拒絕，導致 D-184 須放行的寫入（`proj/link.txt -> home/real.txt`，目標在 `home` 下）被誤擋（`symbolic_link_shows_the_real_file` 失敗，run 53236986172）。修正 `pinned.rs`：連結目標檢查納入全部 `roots` 起點（start/start_link/extra/home）；新檔（無 pin）位於連結時，目標落在 `start` 內才屬 SA-440「新檔於 symlink 位置」陷阱而拒絕，指向 home/extra 的合法連結放行。併同補 `docs/notes/swe/SA-440.md` 2027-01-02 swe-20263059 節（結果／根因／教訓）。

git log --oneline main..HEAD：
$(git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029 log --oneline main..HEAD)

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-config/src/file_update/pinned.rs：pinned_check 連結目標檢查改用 is_under_any_root；無 pin 連結的新檔，目標在 start 內才拒絕（SA-440 陷阱），在 home/extra 放行（D-184 合法連結寫入）。
- docs/notes/swe/SA-440.md：補 2027-01-02 swe-20263059 結果／根因／教訓。

驗收條件（REQ-250 5.3.1 / FR-250-03-10～12 / AC-250-03-10～13）：
- write/edit/NotebookEdit 在核准後、寫入前重新解析並比對 pin；目標被換成連結（含 hard link）或父目錄變成連結 → 拒絕（一般工具錯誤）。
- NotebookEdit 比照 Write；hard link 拒；replace_all 套用到新內容時結果附 note。
- 詢問時無法解析則寫入拒絕；不涵蓋計畫檔、memory、Bash、MCP；D-375 原地寫入不可當防線。
- quick_test.py test oh-my-moda-cli sa440_：QUICK PASS 且項數 > 0（run 53237893321：8 passed，0 failed）。
- oh-my-moda-config --lib pinned 單元測試：QUICK PASS 且項數 > 0（run 53237477127：7 passed，0 failed）。
- module_lint：MODULE-LINT OK（process_tool_call 99 行 ≤ 100；未新增違規）。
- 既有 D 測試不回歸：d133_auto_order 11 passed（run 53238209325）、d134_symlink_scope 4 passed（run 53236671620）、d148_ 23 passed（run 53238443832）、d184_file_change_prompt 13 passed（run 53237654602，含 symbolic_link_shows_the_real_file）。

本次僅修 SA-440 本身的問題；不觸碰「屬其他任務／阻塞於其他 REQ」條件。

**已合入：** PR #1230 1c4b6c99ac5713f33f48094b890ec223f9f48f7d（pr_merge.py）
