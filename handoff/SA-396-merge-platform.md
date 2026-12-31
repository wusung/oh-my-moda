**Task ID:** SA-396
**PR:** #1144 https://github.com/wusung/oh-my-moda/pull/1144
**分支：** SA-396-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-396-swe-20262792
**Head：** f1a6e86458b0d508386fb4131912bbadd59ac1c7
**標題：** 互動輸入列支援游標移動與行內編輯
**開立：** task_pr.py 2027-01-01 02:10:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-396
**分支:** SA-396-swe-20262792

互動模式的輸入列支援游標移動與行內編輯，與 Claude Code 相同。

- 可用方向鍵、Home／End、單字移動與刪除等按鍵，在文字中間插入與刪除；多行內容可上下移動。
- 短貼上變成一般文字，可以逐字編輯；長貼上仍折疊成佔位符，送出時使用完整內容，不再以文字比對展開。
- 貼上內容含控制字元時照原樣當作文字處理，不會觸發按鍵或提早結束貼上。
- 詢問選單的文字欄位使用同一套編輯。
- 已知限制：同時有折疊貼上與打出的控制字元時，會合成一段。

## 測試

Commit `f1a6e8645`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-ui `--lib`：134 項通過（run 53007388632）
- oh-my-moda-cli `--lib`：327 項通過（run 53010925773）
- oh-my-moda-cli `sa396_`：21 項通過（run 53011374243）
- oh-my-moda-cli `sa201_`：11 項通過（run 53011795850）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
