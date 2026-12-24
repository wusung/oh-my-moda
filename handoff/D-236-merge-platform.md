**Task ID:** D-236
**PR:** #751 https://github.com/wusung/oh-my-moda/pull/751
**分支：** D-236-swe-20262360
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-236-swe-20262360
**Head：** 75d31791dbdc27246c2d7c4d80b2e48623602b02
**標題：** D-236: 即時回覆緊接在使用者訊息下方
**開立：** task_pr.py 2026-12-24 07:07:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-236　**分支：** D-236-swe-20262360　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-236-swe-20262360

## 摘要
- 即時顯示的回覆改畫在對話區游標的位置，與完成後同一列；原本先出現在畫面底部，完成後才跳到使用者訊息下方（REQ-315 FR-315-07「位置」、AC-315-17）。
- 回覆與進度列之間至少空一列，對話區已滿時也一樣。
- 串流期間其他執行緒的輸出（MCP 事件、`--debug`、子代理轉送、分類器記錄）改用 `terminal_output::print`，先收起暫時區再印。
- 縮放時不再讓 tmux 把整個畫面（含分隔線）存進捲動紀錄。

## 本次修正（CI run 51450442063 的兩項失敗）
只改測試，產品程式不變。
- **原因一：** CI 沒有 bwrap，啟動時多印兩列警告。測試寫死 30 列與填充列數，完成列放不下而自然捲動。
- **原因二：** 測試看到完成列就送出下一則訊息，這時提示框還沒出現，終端的回顯在對話區多佔一列。
- **`d236_live_position`：** 由實際畫面決定終端高度與填充列數，並等提示框出現才送出。位置的斷言沒有放寬；剩餘空間改為要求恰為 3、2、1、0 列與已滿。
- **`d214_live_reply`：** 只對「沒有換行而且縮窄」套用 AC-315-17 的例外，文字仍不得遺失。
- **`sa210_turn_status`：** 等待錯誤列出現，取代固定的 400 ms。不屬於 D-236，但機器忙碌時會讓完整測試失敗。

## 測試
- `d236_live_position`：有、無 bwrap 的環境各連續 10 次通過。
- `cargo check --workspace --tests` 通過。
- 完整測試 258 個檔：兩次執行合計每個檔都通過；`sa210_turn_status` 修改後有、無 bwrap 各 6 次通過。

## 驗收條件
AC-315-17，以及交接單 L1～L7（`d236_live_position.rs` 共 8 項）。

## 已知限制
- 沒有換行的長段落串流中把終端縮窄，捲動紀錄可能重複幾列文字；沒有底部區殘影，文字也沒有遺失。PM 已核准為 AC-315-17 的例外。
- 少數警告仍直接 `eprintln!`，可能疊到暫時區，由 D-247 處理。

## Commits
```
75d31791d D-236: 即時位置測試依實際畫面決定終端高度與填充列數
1daee05c6 Merge branch 'main' into D-236-swe-20262360
95d9361d1 D-236: 併入 main（含 D-216）
41632ed9b D-236: 即時回覆緊接在使用者訊息下方
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #751 0669eda243c41e3b735ef5627786d197d501c548（pr_merge.py）
