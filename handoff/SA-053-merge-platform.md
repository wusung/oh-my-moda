**Task ID:** SA-053
**PR:** #1121 https://github.com/wusung/oh-my-moda/pull/1121
**分支：** SA-053-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-053-swe-20262775
**Head：** 5511a2ab2be336658b5d30c029364b00a71d07a5
**標題：** /teleport 能返回原會話，-p --teleport 會送出請求
**開立：** task_pr.py 2026-12-31 23:26:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-053
**分支:** SA-053-swe-20262775

`/teleport` 能返回原會話，`-p --teleport` 會送出請求（REQ-053 AC-053-04）。

## 改動
- 一般啟動的會話用 `/teleport <id>` 切換後，`/teleport` 可以返回原會話；原會話還沒有訊息時也可以。
- `echo x | ommd -p --teleport <id>` 原本沒有送出請求就以結束碼 0 結束，現在以該會話的歷史送出。沒有 `-p` 時行為不變。
- 連續切換時返回前一個會話，與原本相同。

## 測試
Commit `5511a2ab2`：

- oh-my-moda-cli `--lib`：318 項通過（run 52988421882）
- oh-my-moda-cli `sa053_`：4 項通過（run 52988734705）
- oh-my-moda-cli `d124_`：16 項通過（run 52989043616）
- oh-my-moda-cli `d311_`：6 項通過（run 52989420723）
- oh-my-moda-cli `sa040_`：7 項通過（run 52989769713）
- oh-my-moda-cli `sa318_`：38 項通過（run 52990096226）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1121 5daf5eb8efe2a8b0ad5bb8b944c5099330e78153（pr_merge.py）
