**Task ID:** D-214
**PR:** #744 https://github.com/wusung/oh-my-moda/pull/744
**分支：** D-214-swe-20262355
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-214-swe-20262355
**Head：** 34aa248be3f8460aa949b6b6e5475cbb4e664b2b
**標題：** D-214: 互動模式即時顯示回覆，中斷後保留文字
**開立：** task_pr.py 2026-12-24 01:14:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
互動模式工作中只看得到進度列，回合結束才一次印出整份回覆；按 Esc 中斷後，已收到的文字沒有顯示。

## 改動
- 模型的文字邊收邊顯示：已確定的列寫進對話區，未確定的部分（沒有換行的長段落、未收完的表格）顯示在底部區最上方，不會進入捲動紀錄。
- Esc、Ctrl+C、斷線或重新請求時，已收到的文字轉成正式的列留在畫面；重新請求的回覆另起一則 `● `。
- 工具呼叫前的文字與最終回覆，已即時顯示過就不再印。達到回合上限時的收尾文字會放進錯誤訊息，因此不即時顯示。
- 重繪最多每 100 ms 一次；未確定的文字過長時只轉換最後一段。

主要程式：`agent/src/live_reply.rs`、`cli/src/live_reply.rs`、`cli/src/bottom_bar/live.rs`。

`-p`、`--output-format`、stdout 不是終端、逐行模式、會話紀錄與送給模型的歷史都不變。

## 測試
- 併入 main 後執行全部測試檔：3854 passed、0 failed、9 ignored；`MODULE-LINT OK 903`。
- 新增 `d214_live_reply.rs` 8 項 PTY 測試：即時顯示、隨機切段 24 種、中斷與斷線、縮放、工具與核准詢問、重新請求、回合上限、CPU 時間。即時顯示與中斷兩項在修正前的程式上失敗。
- 以 tmux 在串流中縮放 6 種尺寸組合，捲動紀錄沒有殘影。
- 新舊執行檔在 6 種不變的情境下，輸出、會話檔與請求內容相同。
- `sa210_turn_status.rs` 只改完成列的比對方式：回覆現在比底部區最後一次重繪早印出，測試不能再依賴兩者的先後。

## 已知限制
- 終端太小而改用逐行輸出時，仍在回合結束才印出。
- 使用 fallback 模型的 stderr 通知改在回覆之後出現。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #744 de00f60bd6ea04ac70ac350625147431a71e1376（pr_merge.py）
