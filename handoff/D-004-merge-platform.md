**Task ID:** D-004
**PR:** #350 https://github.com/wusung/oh-my-moda/pull/350
**分支：** D-004-swe-20261764
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261764
**Head：** 629c66510b26a2d07c5f1ec3e2203644487e5799
**標題：** D-004 Redo：修正 instance root_pane 路徑與 ETXTBSY 並行寫入競態
**開立：** task_pr.py 2026-12-19 02:15:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-004
分支: D-004-swe-20261764
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261764/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-swe-20261764.md

HEAD vs main (`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-004-swe-20261764 log --oneline main..HEAD`):
629c66510 D-004: 修正 instance root_pane 路徑與 ETXTBSY 並行寫入競態

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/instance.rs：list_instances 的 root_pane 解析支援陣列與物件兩種格式，補 panes 兜底與 _ wildcard 分支，加型別標註避免 unwrap_or 推導為長度-0 陣列引用
- oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs：假 herdr 改用 std::sync::Once 僅安裝一次，消除並行測試重複寫入同一腳本導致 ETXTBSY（Text file busy）；補 Permissions 匯入、修正 JSON 結尾、移除 eprintln 偵錯碼

驗收條件：
- instance 整合測試 9/9 通過（單獨執行）
- cargo test --workspace --no-fail-fast 全通過（0 失敗）
- cargo check --workspace --tests 無錯誤

Co-Authored-By: Claude Code <noreply@anthropic.com>
