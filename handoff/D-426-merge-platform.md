**Task ID:** D-426
**PR:** #1173 https://github.com/wusung/oh-my-moda/pull/1173
**分支：** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**Head：** fa76bbc93973362231104e6faf6dddaf2a45d1fc
**標題：** D-426: 將目前 main 合入分支，解決 PR #1173 與 main 衝突
**開立：** task_pr.py 2027-01-01 16:47:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-426
**分支:** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-426-swe-20262933.md

`git merge main`（不 rebase／force）再次在 worktree 內執行，將目前 main（b4ac753dbd）併進分支；PR #1173 與 main 的衝突位於
oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs，已依字母序保留 main 的 `mod d420_session_start_long`、`mod d428_forged_gitfile`，
並加入 D-426 的 `mod d426_sandbox_state_dirs`。修正與 `docs/notes/swe/D-426.md` 尾追加的 `## 2027-01-01 swe-20262933`
修正筆記（結果／根因／教訓，引用 handoff/D-426-verify-fail.md）同一個 commit。

`git log --oneline main..HEAD`：
fa76bbc939 Merge branch 'main' into D-426-swe-20262792
8640209418 Merge branch 'main' into D-426-swe-20262792
f8186dbc42 D-426: 以目前 main 重新合併分支，解決 PR #1173 測試模組註冊衝突
2f1bbe3e05 Merge branch 'main' into D-426-swe-20262792
470b079d8c D-426: 將目前 main 合入分支，解決 PR #1173 與 main 衝突，並補寫修正筆記
d5cc132071 Merge branch 'main' into D-426-swe-20262792
a77269cc57 D-426: 將 main 併入分支，解決 PR #1173 測試模組註冊衝突
a008627cb3 D-426: 記錄 PR #1173 與 main 衝突的修正筆記
9720d06b7b D-426: 狀態目錄的佔位改為目錄
cab11a08c9 D-426: 沙箱把兩個狀態目錄佔位成 JSON 檔的重現測試

驗收條件：
- 分支可與目前 main 乾淨合併（`git merge main` 無殘留衝突，main 為合併提交第二父提交）。
- `quick_test.py test oh-my-moda-cli d426_`：GitHub quick-test workflow 因 runner 環境問題（`GIT_CONFIG_GLOBAL=/dev/null` 導致 `/dev/null.lock` 權限錯誤，於 checkout 階段失敗）連續三次 QUICK FAIL，與程式碼無關；quick-test 僅供開發參考，不列入合併判定（合併判定以 ci.yml 為準）。合併前請以 `cargo test -p oh-my-moda-cli --test it d426_` 在 ci.yml 驗證。

Co-Authored-By: Claude Code <noreply@anthropic.com>
