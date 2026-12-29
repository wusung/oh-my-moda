**Task ID:** SA-334
**PR:** #1000 https://github.com/wusung/oh-my-moda/pull/1000
**分支：** SA-334-swe-20262649
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-334-swe-20262649
**Head：** be93398935dea5aaa150440a26098c9ec3cb32d9
**標題：** safe mode 停用 AGENTS.md，背景工作階段重啟後仍有效
**開立：** task_pr.py 2026-12-30 03:16:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-334，REQ-051 FR-051-01、02、08、09）

safe mode 停用其餘的自訂項目，並讓背景工作階段重啟後維持 safe mode：

- 不再載入 `AGENTS.md`（使用者層、專案層、local，以及 `@` 附檔時的子目錄），也不載入自訂輸出樣式。
- 執行結束後不自動寫入記憶；`memory` 工具保留（AC-051-13 要求工具清單相同）。
- 以環境變數或設定檔啟用的 safe mode，會寫進背景工作階段的紀錄；`ommd respawn` 與 `ommd attach` 之後仍為 safe mode。
- 啟動提示改為與實際行為一致，略過的指示檔路徑寫入 debug log。

MCP、`--agents` 與 `CLAUDE_CODE_SAFE_MODE` 已由 #892 實作，本 PR 只補測試（AC-051-01～03、11、14）。

## 說明

- `~/.claude/keybindings.json` 目前沒有套用按鍵的功能，不需處理。
- 驗收腳本 `SA-051.sh` 由 qa 依 REQ-051 改嚴，不在本 PR。

## 測試（GitHub Actions）

- config 單元測試：`safe_mode`、`output_style`
- agent 單元測試：`claude_md`、`mentions`
- cli 整合測試：`sa334_`、`d174_`、`d145_`、`d179_`、`sa329_`、`claudemd_injection`、`d169_`、`d248_`、`d114_`、`background_mode`、`sa104_`、`d187_background`

以上全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1000 6e1435b60a83209610d5165c60989fe32c0816a6（pr_merge.py）
