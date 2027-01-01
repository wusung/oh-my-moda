**Task ID:** D-423
**PR:** #1180 https://github.com/wusung/oh-my-moda/pull/1180
**分支：** D-423-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796
**Head：** d33da36b10177c742ff94d799d9f39d9584d0292
**標題：** 貼上超過 64 KiB 的內容不再截斷
**開立：** task_pr.py 2027-01-01 10:39:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-423
**分支:** D-423-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796

一次貼上超過 64 KiB 的內容時，完整送給模型；以前會從 64 KiB 處截斷，而且畫面上看不到警告。

- 單行上限只套在逐字輸入的內容；超過時仍會截斷，警告現在會顯示在畫面上。
- `/` 命令的參數與 `!` 命令含大量貼上時，同樣不再截斷。
- 回合進行中送出的訊息合計超過 64 KiB 時，內容留在輸入列並提示 `Message queue is full`，這是既有行為，補了測試與說明。
- 一併修正 D-424：貼上快取遺失時，通知只印一行，以前印兩行。

## 本次修正（重推 PR #1180）

PR #1180 與 main 衝突（head b014cbe4c），GitHub 無法合併，退回原因：衝突（實作缺陷）。在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796` 內執行 `git merge main`（不 rebase／force）解決衝突：

- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：分支端的 `mod d423_paste_limit;` 與 main 端的 `mod d378_plans_dir_scope;` 在同一處字母序位置插入，已依字母序保留兩行。行為不變。
- `docs/notes/swe/D-423.md`：補上本輪修正筆記（結果、根因、教訓），與修正同一個 commit。

與修正同一筆提交：

```
d33da36b10 D-423: 合入 main 並解決 PR #1180 與 main 的合併衝突
a5c7fa8a5d D-423: 合入 main 並解決 PR #1180 與 main 的合併衝突
b014cbe4c4 D-423: ! 尚無執行功能，測試改為核對送出的文字
ed019b3218 D-424: 貼上快取遺失的通知只印一行
3e6390614d D-423: 貼上的內容不受 64 KiB 單行上限截斷
```

驗收條件：
- 分支可與目前 main 乾淨合併（`git merge main` 無殘留衝突，merge 後 `main` 為第二父提交）。
- `quick_test.py test oh-my-moda-cli d42`：QUICK PASS（12 passed，https://github.com/wusung/oh-my-moda/actions/runs/53076730822）。

不在本單：貼上內容的標記方式（D-425）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
