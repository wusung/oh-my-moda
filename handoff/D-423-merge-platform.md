**Task ID:** D-423
**PR:** #1180 https://github.com/wusung/oh-my-moda/pull/1180
**分支：** D-423-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796
**Head：** 0e39a5438c2bf574f6060827a832e82e783de37d
**標題：** 貼上超過 64 KiB 的內容不再截斷（解與 main 衝突，重推 PR #1180）
**開立：** task_pr.py 2027-01-01 17:32:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-423
**分支:** D-423-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796

本次修正（重推 PR #1180）：

PR #1180 與 main 衝突，GitHub 無法合併（退回原因：衝突；分類：實作缺陷）。在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796` 內執行 `git merge main`（不 rebase／force）並解決衝突：

- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：分支端的 `mod d423_paste_limit;` 與 main 端在同一字母序區間新增的模組（`mod d428_forged_gitfile;` 等）已依字母序並存（d420 → d423 → d428），行為不變。
- `docs/notes/swe/D-423.md`：補上本輪修正筆記（結果、根因、教訓），與修正同一個 commit。

與修正同一筆提交（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796 log --oneline main..HEAD`）：

```
0e39a5438c D-423: 與 main 合併並解決 PR #1180 與 main 的合併衝突（tests/it/main.rs 模組註冊行）
d33da36b10 D-423: 合入 main 並解決 PR #1180 與 main 的合併衝突
a5c7fa8a5d D-423: 合入 main 並解決 PR #1180 與 main 的合併衝突
b014cbe4c4 D-423: ! 尚無執行功能，測試改為核對送出的文字
ed019b3218 D-424: 貼上快取遺失的通知只印一行
3e6390614d D-423: 貼上的內容不受 64 KiB 單行上限截斷
```

驗收條件：
- 分支可與目前 main 乾淨合併（`git merge main` 無殘留衝突，merge 後 main 為第二父提交；已在 0e39a5438c 完成）。
- `quick_test.py test oh-my-moda-cli d42`：QUICK PASS（16 passed，0 failed，https://github.com/wusung/oh-my-moda/actions/runs/53119418786）。

不在本單：貼上內容的標記方式（D-425）。
