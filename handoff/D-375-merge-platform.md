**Task ID:** D-375
**PR:** #1189 https://github.com/wusung/oh-my-moda/pull/1189
**分支：** D-375-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792
**Head：** cd841f994e96a65f47fa97aa117b63ea9959e3bf
**標題：** 主機端改寫檔案後，執行中沙箱的保護不再消失
**開立：** task_pr.py 2027-01-01 11:54:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-375
**分支:** D-375-swe-20262792

ommd 改寫受保護或隱藏的檔案時直接寫入原檔，執行中沙箱命令的限制不會消失（安全修正）。

- 以前以「暫存檔加改名」取代檔案，會卸除執行中沙箱對該檔的掛載：設定檔變成可寫，憑證庫變成可讀。
- 現在既有的檔案一律在同一個 inode 寫入，寫入失敗時寫回舊內容；寫入期間持有檔案鎖，等待有上限。檔案不存在時照原本方式建立。
- 範圍：設定檔、`~/.ommd.json`、信任清單、憑證庫、外掛註冊檔、`auto-mode reset`、`NotebookEdit`。
- 讀取憑證庫與外掛註冊檔時，若內容不完整會稍候重讀一次。
- `reset-project-choices` 遇到 `.claude` 或 `settings.local.json` 是連結時拒絕寫入。
- 檔案沒有擁有者寫入權限時改為回報錯誤，不再取代檔案。
- 其他程式以改名取代這些檔案時仍會失去保護，已寫入使用說明；憑證庫首次建立的情況由 D-361 處理。
- `d375_` 的沙箱案例需要 bwrap，由本 PR 的 CI 執行；quick-test 會略過。

## 測試

Commit `cd841f994`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1356 項通過（run 53083764326）
- oh-my-moda-agent `--lib`：1746 項通過（run 53084054111）
- oh-my-moda-cli `--lib`：318 項通過（run 53084351199）
- oh-my-moda-cli `d375_`：6 項通過（run 53084658746）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
