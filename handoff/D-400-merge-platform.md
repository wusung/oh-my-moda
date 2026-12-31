**Task ID:** D-400
**PR:** #1151 https://github.com/wusung/oh-my-moda/pull/1151
**分支：** D-400-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-400-swe-20262792
**Head：** 2c0cc23b968fd201764d408459aea9e9c024071c
**標題：** 網頁擷取的核准選單顯示實際主機
**開立：** task_pr.py 2027-01-01 02:47:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-400
**分支:** D-400-swe-20262792

`webfetch` 的核准選單顯示實際連往的主機。

- 標題下一列顯示 `the model wants to fetch content from <主機>`。主機由送出請求所用的解析器取得：`https://trusted.example@evil.example/` 顯示 `evil.example`。不含帳號密碼與埠號；網址無法解析時寫 `(invalid URL)`。
- 主機過長時折行，不省略；內容超過畫面高度時，在原因列之前再顯示一次。
- 文字詢問（沒有固定底部區時）不變。

## 測試

Commit `2c0cc23b9`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1727 項通過（run 53014383945）
- oh-my-moda-cli `d400_`：2 項通過（run 53016227836）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
