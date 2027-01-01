**Task ID:** D-433
**PR:** #1190 https://github.com/wusung/oh-my-moda/pull/1190
**分支：** D-433-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792
**Head：** edd623e42d81140776ade62abf1516feec7b53e1
**標題：** 沙箱擋住建立不存在的憑證與授權檔
**開立：** task_pr.py 2027-01-01 06:21:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-433
**分支:** D-433-swe-20262792

安全修正：沙箱設定允許寫入家目錄時（例如 `allowWrite` 含 `~/`），沙箱內的命令可以建立原本不存在的憑證與授權檔，例如 `~/.ssh/authorized_keys` 或 ommd 遠端控制的授權金鑰。現在這些位置不存在時也不能建立。

- 命令執行期間，主機上會出現佔位檔或空目錄，結束後移除；期間主機端寫入的內容會保留。
- 多個沙箱命令同時執行時共同持有佔位，先結束的不會解除其他命令的保護。
- 使用者層 `allowWrite` 明列該位置本身，或其中的檔案（例如 `~/.ssh/known_hosts`）時仍可寫；專案設定不能放行。
- 佔位的憑證庫視為不存在，只有舊版憑證庫的使用者不會因此被登出。

範圍為 SSH、Claude Code 與 ommd 的憑證位置；其他服務的位置由 D-437 處理。

Commit `edd623e42`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1331 項通過（run 53044979643）
- oh-my-moda-agent `--lib`：1736 項通過（run 53045402588）
- oh-my-moda-cli `d433_`：7 項通過（run 53046053158）
- oh-my-moda-cli `sa353_`：18 項通過（run 53047092214）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
