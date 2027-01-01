**Task ID:** D-426
**PR:** #1173 https://github.com/wusung/oh-my-moda/pull/1173
**分支：** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**Head：** 97cc2a5bc95e57a0d5912b523b8277ce66827101
**標題：** D-426: 將目前 main 合入分支，解決 PR #1173 與 main 衝突
**開立：** task_pr.py 2027-01-01 19:27:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-426
**分支:** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-426-swe-20262933.md

再次在 worktree 內執行 `git merge main`（不 rebase／force），將目前 main 併進分支，解決 PR #1173 與 main 的衝突，同一張 PR 更新並重新 review。

衝突位於兩個檔，皆已解決：
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：tests 模組註冊衝突，依字母序保留 main 的 `mod d420_session_start_long`、`mod d428_forged_gitfile`，並加入 D-426 的 `mod d426_sandbox_state_dirs`；移除前輪殘留的 `>>>>>>> main` 衝突標記（即之前 CI build 編譯失敗、無失敗測試的根因）。
- `DEPLOYMENTS.md`：部署紀錄追加衝突，main 版是 ours 的嚴格超集（2793→2800 行，只多 main 新增一筆部署紀錄），取 main 版。

`git log --oneline main..HEAD`：
97cc2a5bc9 D-426: 再次以目前 main 合入分支，解決 PR #1173 與 main 衝突（DEPLOYMENTS.md 部署紀錄取 main 版；tests/it/main.rs 依字母序並存 d420/d426/d428；筆記同一 commit 補寫 2027-01-01 swe-20262969 修正記錄）
7f55faa7a4 D-426: 移除 tests/it/main.rs 合併殘留的 >>>>>>> main 衝突標記（保留 main 的 mod d420/d428 與 D-426 的 mod d426）
cb0ba5eefe D-426: 以目前 main 合入分支，解決 PR #1173 與 main 衝突；tests/it/main.rs 依字母序並存 d420/d426/d428，並補寫 2027-01-01 swe-20262969 修正筆記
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
- `quick_test.py test oh-my-moda-cli d426_`：QUICK PASS，1 passed，0 failed（run https://github.com/wusung/oh-my-moda/actions/runs/53131652769）。quick-test 連續三次因 runner 環境（`GIT_CONFIG_GLOBAL=/dev/null` 導致 `/dev/null.lock` 權限錯誤，於 checkout 階段失敗）QUICK FAIL，與程式碼無關，僅供開發參考，不列入合併判定；合併判定以 ci.yml 為準。

修正筆記：`/home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792/docs/notes/swe/D-426.md` 尾節 `## 2027-01-01 swe-20262969`（結果、根因、教訓，引用 handoff/D-426-verify-fail.md）。

Co-Authored-By: Claude Code <noreply@anthropic.com>
