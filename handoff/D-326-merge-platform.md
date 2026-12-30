**Task ID:** D-326
**PR:** #1022 https://github.com/wusung/oh-my-moda/pull/1022
**分支：** D-326-swe-20262679
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-326-swe-20262679
**Head：** 3233f9cbfff678fff723224723efeea912df6624
**標題：** MCP 伺服器一啟動就結束時，錯誤訊息包含 stderr
**開立：** task_pr.py 2026-12-30 08:09:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
MCP 伺服器一啟動就結束時，錯誤訊息偶爾只有 `Broken pipe`，看不到伺服器印出的原因。

- 根因：ommd 等到子程序結束就取 stderr，但讀 stderr 的背景工作可能還沒讀完。
- 修正：子程序結束後，再等 stderr 讀到結尾，最多 500 毫秒。伺服器留下的子程序可能一直握著管線，所以要有上限。

## 行為變更

伺服器結束後仍有子程序握著 stderr 時，連線失敗的訊息最多晚 500 毫秒出現。

## 測試（GitHub Actions）

- 新增 `d326_`：伺服器結束後 0.2 秒才印出原因、連續 50 次都有原因、留下的子程序不會拖住錯誤訊息。
- 既有測試：`oh-my-moda-mcp` 整套（整合 107 項、單元 30 項），以及 cli 的 `sa359_`（43 項）。
- 全部在最終 commit `3233f9cbf` 上通過，`d326_` 跑了兩次。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1022 9c5fbee8cce2a34022263c702250ce758706ab0f（pr_merge.py）
