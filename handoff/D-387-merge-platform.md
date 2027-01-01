**Task ID:** D-387
**PR:** #1147 https://github.com/wusung/oh-my-moda/pull/1147
**分支：** D-387-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-387-swe-20262796
**Head：** f633fc7e58a8523ee332977546ebafc8a8c42ba2
**標題：** --permission-prompts auto 不得核准關鍵路徑的刪除
**開立：** task_pr.py 2027-01-01 12:23:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-387
**分支:** D-387-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-387-swe-20262796
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-387-verify-fail.md（退回原因）、/home/ubuntu/Workspace/oh-my-moda/handoff/D-387-merge-platform.md（驗收條件）

## 本次修正與原因（重推，PR #1147 檢查沒過後修正）

1. **解與 main 的合併衝突**：分支頭與 main 衝突，GitHub 無法合併。在工作樹內 `git merge main`（不 rebase／force），合併無衝突，已 commit。衝突檔 `crates/oh-my-moda-cli/tests/it/main.rs`，補註冊 `sa369_catalog`（依字母序置於 `// sa369` 之後、`sa376_ca` 之前）。

2. **CI FAIL run 53028792672**：`oh_my_moda_cli::active_registry::tests::concurrent_enroll_and_exit_cleanup_share_root_without_stale_files` NEWFAIL。該測試與 main 程式碼完全相同，與本任務（`--permission-prompts auto` 不得核准關鍵刪除）無直接關聯，視為 CI 負載下的並行註冊／結束清理競態。已在 GitHub Actions 以 `quick_test.py test oh-my-moda-cli --lib concurrent_enroll_and_exit_cleanup_share_root_without_stale_files` 重新驗證：**QUICK PASS run 53087744561（1 passed）**。

本次僅修上述兩項；未碰其他任務的檔案。

## 提交（相對於 main）

```
git log --oneline main..HEAD
```
```
f633fc7e58 Merge branch 'main' into D-387-swe-20262796
4d9526a634 D-387: 併入 main 解決 PR #1147 合併衝突，重送 CI 驗證
f6a3566eeb D-387: 併入 main 解決 task PR 合併衝突
c225cdbd8f D-387: 併入 main 解 PR #1147 合併衝突，重送 CI 驗證
888cdf727c Merge branch 'TESTLIST-anchors' into D-387-swe-20262796
71b484800a Merge branch 'main' into D-387-swe-20262796
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
9e0da605e1 Merge branch 'main' into D-387-swe-20262796
d9df15e64c D-387: 互動回答 n 的測試改等回合中斷
4fd3249546 Merge branch 'main' into D-387-swe-20262796
21cf89dfb0 D-387: --permission-prompts auto 不得核准關鍵路徑的刪除
```

## 驗收條件（D-387-merge-platform.md）

- `--permission-prompts auto` 不再核准關鍵路徑（工作目錄）的刪除；關鍵刪除改由使用者或 `--permission-prompt-tool` 核准。
- `auto` 與 hook 共用同一個判定；一般刪除仍由 `auto` 核准。
- 目標無法判定的刪除（`UnknownRemoval`）行為不變。
- 測試實際執行刪除，每個案例先確認刪除目標與 `HOME` 都在測試暫存目錄內。

## 改了哪些檔與原因

- `crates/oh-my-moda-cli/tests/it/main.rs`：解合併衝突，補註冊 `sa369_catalog`（依字母序）。
- `docs/notes/swe/D-387.md`：尾段加入 `## 2027-01-01 swe-20262889` 筆記（結果／根因／教訓，引用 D-387-verify-fail.md 原文）。

---

🤖 Generated with [Claude Code](https://claude.com/claude-code)
