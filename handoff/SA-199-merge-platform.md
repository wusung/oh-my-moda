**Task ID:** SA-199
**PR:** #1174 https://github.com/wusung/oh-my-moda/pull/1174
**分支：** SA-199-pr1-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-199-pr1-swe-20262788
**Head：** 242c532c087755c8a2a8055995d5426a1669edf0
**標題：** 檔案檢查點的儲存與還原（尚未啟用）
**開立：** task_pr.py 2027-01-01 03:50:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-199
**分支:** SA-199-pr1-swe-20262788

檔案檢查點第 1 張：編輯前保存檔案版本，並能把檔案與對話還原到某個檢查點。**本張尚未啟用**，使用者看不到任何變化；`/rewind` 等介面在後續 PR。

- 快照存在會話目錄下，以內容雜湊命名；單一檔案上限 32 MiB，保留最近 100 個檢查點。連結、硬連結與過大的檔案不保存，還原時列為略過。
- 還原時逐層開啟目錄、不跟隨連結，以改名取代；快照不齊時一個檔案都不改。
- 沙箱內會話目錄固定唯讀，`allowWrite` 含 `~/.moda` 時，沙箱內的命令也不能改寫快照清單。

Commit `242c532c0`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1733 項通過（run 53021923906）
- oh-my-moda-agent `sa199_`：19 項通過（run 53025213520）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
