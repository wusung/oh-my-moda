**Task ID:** D-416
**PR:** #1175 https://github.com/wusung/oh-my-moda/pull/1175
**分支：** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796
**Head：** dabbe8ac259fe3fd02657149b432c383337761c9
**標題：** 停用 hook 的設定也套用到狀態列命令
**開立：** task_pr.py 2027-01-01 06:46:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-416
**分支:** D-416-swe-20262796

修正安全問題：設定停用 hook 之後，狀態列命令（`statusLine`）仍會執行。

- managed 設定 `disableAllHooks: true`：所有狀態列命令都不執行。
- managed 設定 `allowManagedHooksOnly`，或其他設定檔設定 `disableAllHooks`：只執行 managed 的 `statusLine`。managed 沒有設定時，顯示內建狀態列。
- 專案設定的 `disableAllHooks: false` 不能解除使用者的停用。會話中改設定檔，限制仍然有效。
- `--bare` 本身不停用狀態列命令，與 Claude Code 相同。

Commit `00299743b`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1329 項通過（run 53019520949）
- oh-my-moda-cli `d416_`：6 項通過（run 53020044414）
- oh-my-moda-cli `d174_`：24 項通過（run 53021187907）
- oh-my-moda-cli `sa096_`：5 項通過（run 53025052799）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
