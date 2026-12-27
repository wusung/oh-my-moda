**Task ID:** MAIN-CI-fail-af129325f87a
**PR:** #889 https://github.com/wusung/oh-my-moda/pull/889
**分支：** MAIN-CI-fail-af129325f87a-swe-20262509
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-af129325f87a-swe-20262509
**Head：** f03a308a69e1dcdc6c1e82b09f2cb06150d53547
**標題：** 修正縮放時輸入列草稿遺失，使「dr」+「aft」合併為「draft」
**開立：** task_pr.py 2026-12-27 09:07:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-CI-fail-af129325f87a
Branch: MAIN-CI-fail-af129325f87a-swe-20262509
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-af129325f87a-swe-20262509
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-af129325f87a-swe-20262509.md

git log --oneline main..HEAD:
f03a308a6 MAIN-CI-fail-af129325f87a: 修正縮放時輸入列草稿遺失，使「dr」+「aft」合併為「draft」

Files changed:
- oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar.rs: 新增 take_input_draft()，將縮放時的輸入列草稿 (content.input) 取出並清空，讓後續輸入能與它合併；將 BUSY 改為 pub 以供 bar_input 讀取。
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/bar_input.rs: Waiter::run 僅於 turn 期間 (BUSY==true) 將 draft 餵給編輯器；若 typed 已經以 draft 開頭（來自 pending 的重複）避免重複；idle 時不取用，避免覆蓋編輯器內容（如 ↑ 取回的 m1, m2, dr）。
- docs/notes/swe/MAIN-CI-fail-af129325f87a.md: 根因與修正筆記。

Root cause: bottom_bar::give_up 只把輸入列草稿印到對話區，未將其留入逐行輸出管道；高負載下後續輸入與 pending 中的草稿時序錯置，導致送出 aft 而非 draft，d198_queue_edges::shrinking_below_the_threshold_keeps_everything 失敗。

Acceptance criteria:
- cargo check --workspace --tests 通過（僅既有警告，無錯誤）。
- d198_queue_edges::shrinking_below_the_threshold_keeps_everything 本機 15 輪連續通過；d198_queue 11/11、d252_resize 9/9 無迴歸。
- CI 為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #889 05c9cc61d8cf503f9c8025a840c00936c06b80a7（pr_merge.py）
