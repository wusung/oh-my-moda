**Task ID:** D-252
**PR:** #760 https://github.com/wusung/oh-my-moda/pull/760
**分支：** D-252-swe-20262370
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-252-swe-20262370
**Head：** 471e97869f76fa66f556065a1326517fe1ad2374
**標題：** D-252: 終端縮放後底部區完整恢復（含 D-211）
**開立：** task_pr.py 2026-12-24 11:03:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
終端縮放停下後 1 秒內完整恢復固定底部區，回合中、詢問中、回合剛結束與閒置中都適用；草稿與排隊訊息保留。D-252 與 D-211 分開 commit。

**根因**：回合中縮到放不下後，要到下一次提示框才恢復。若第 3 個回合在放大前結束，提示框會以舊寬度逐行印出，之後由不檢查終端大小的 `watch_loop` 等待輸入，再放大也沒有反應。D-252 的 CI 失敗與 D-211 是同一個缺口。

**做法**
- 新檔 `bottom_bar/resize.rs`：以大小加 SIGWINCH 次數判斷縮放，停下 50 ms 後重繪；恢復前先收回逐行輸出的草稿或提示框。
- 詢問中的縮放由詢問的等待迴圈處理。
- 焦點監看、`/usage` 按鍵、背景審查的等待迴圈都沿用同一條恢復路徑（D-211）。
- 縮放後其他執行緒印出內容時不再留下殘字。

**測試**
- 原本偶發失敗的測試在高負載下 50／50 通過，等待條件未改。
- 新增 `d252_resize`（9 個）與 `d211_idle_resize`（3 個）；未修正的程式上分別有 7 個與 3 個失敗。沒有 bwrap 時也通過。
- 併入 main 後的完整測試：4,043 個通過、1 個失敗。失敗的是 `d242_key_endpoint` 的 `ac25_login_during_a_session_blocks_the_next_request`，重跑 20／20 通過；原因是互動 `/login` 先印提示才關閉回顯，屬既有缺陷，已回報 lead，本 PR 未改。

**已知限制**：終端處理重繪到一半時縮放，或回合中在約 100 ms 內縮到 15 欄左右再放大，仍可能留下殘影。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #760 42516514a1ee43786ef9d54660510887114c56b0（pr_merge.py）
