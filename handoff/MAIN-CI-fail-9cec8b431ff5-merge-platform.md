**Task ID:** MAIN-CI-fail-9cec8b431ff5
**PR:** #679 https://github.com/wusung/oh-my-moda/pull/679
**分支：** MAIN-CI-fail-9cec8b431ff5-swe-20262301
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-9cec8b431ff5-swe-20262301
**Head：** 7c357ac2d95be400e16d30ec757e9ad21e9e3d12
**標題：** MAIN-CI-fail-9cec8b431ff5: read_managed 測試補第三個參數
**開立：** task_pr.py 2026-12-23 09:31:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正 main 的測試編譯失敗（E0061）。

- 根因：#643（D-141）把 `read_managed` 改為三個參數，#644（D-113）新增的測試仍傳兩個；兩張各自可編譯，合併後失敗。
- 修正：`settings/layer_merge/model_origins/tests.rs` 第 95 行補 `&mut Vec::new()`。只改測試，不改產品碼。
- 驗證：未在本機編譯，由本 PR 的 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #679 dd3aea5c026675bb1b00c5f668ca14e7d472d14a（pr_merge.py）
