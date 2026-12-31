**Task ID:** D-405
**PR:** #1165 https://github.com/wusung/oh-my-moda/pull/1165
**分支：** D-405-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796
**Head：** c70f4c3ddd81a3f390c119b20aa7e8dce5b844da
**標題：** 帶 if 的 hook 不能核准工具呼叫
**開立：** task_pr.py 2027-01-01 06:02:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-405
**分支:** D-405-swe-20262796

ommd 尚未支援 hook 的 `if` 欄位，以前會忽略它：只想核准 `npm test` 的 hook，實際上核准了所有命令。這張 PR 先止血，`if` 的比對在後續 PR。

- 帶 `if` 的 hook 不能核准。`PreToolUse` 的 `allow`／`approve` 視為沒有決定，`PermissionRequest` 的核准與其中的改寫不採用。
- `PreToolUse` 的 `updatedInput` 仍會改寫，改寫後的輸入照一般權限流程重新判定。
- 拒絕、詢問、結束碼 2 等照舊生效。
- 設定檔中有帶 `if` 的 hook 時，每個檔案、每個事件警告一次，不含條件與命令內容。
- 適用設定檔、外掛、代理定義與 HTTP hook。

這是行為變更：依賴帶 `if` 的 hook 自動核准的設定，會改為詢問；`-p` 則依權限規則拒絕。

Commit `423378477`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1329 項通過（run 53011913767）
- oh-my-moda-agent `--lib`：1724 項通過（run 53020736395）
- oh-my-moda-cli `d405_`：10 項通過（run 53019130824）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
