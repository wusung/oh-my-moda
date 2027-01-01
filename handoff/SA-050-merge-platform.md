**Task ID:** SA-050
**PR:** #1184 https://github.com/wusung/oh-my-moda/pull/1184
**分支：** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**Head：** c1fbe466ae7fa0dcae4864f5e0ab323018c90723
**標題：** --restricted 不使用使用者與專案的設定與內容
**開立：** task_pr.py 2027-01-01 06:03:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-050
**分支:** SA-050-swe-20262795

REQ-050 第 2 批：`--restricted`（或 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1`）不再使用使用者與專案提供的內容。

- **設定檔：** 不讀使用者、專案、local 三層；`--settings` 與受管設定照常。
- **自動探索：** 不載入指示檔、`REVIEW.md`、自動記憶、skills、commands、代理檔、output style、各範圍的 MCP 伺服器與已安裝的外掛；命令列明確指定的照常。
- **寫入：** 會改寫設定或登錄檔的子命令結束碼為 1，檔案不變；會話內的變更只影響本次會話。
- **權限：** 拒絕 `bypassPermissions`；使用者受理過的程式清單不再放行呼叫；repo 的 git 設定不能執行程式。
- **背景工作階段：** 子行程沿用同樣的限制。

檔案工具的可讀寫範圍尚未限制，屬第 3 批；`--restricted` 不是安全邊界，說明已寫入 `docs/usage.md`。

Commit `c1fbe466a`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1330 項通過（run 53020800095）
- oh-my-moda-agent `--lib`：1724 項通過（run 53024727090）
- oh-my-moda-cli `--lib`：318 項通過（run 53027919960）
- oh-my-moda-cli `sa050_`：30 項通過（run 53044935154）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
