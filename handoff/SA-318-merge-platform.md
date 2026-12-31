**Task ID:** SA-318
**PR:** #1057 https://github.com/wusung/oh-my-moda/pull/1057
**分支：** SA-318-swe-20262716
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-20262716
**Head：** 03d6aecfbb698631da19f795648b53a8419fea5f
**標題：** -p 的本機斜線指令直接輸出結果，不送給模型
**開立：** task_pr.py 2026-12-31 08:15:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-318（REQ-296 FR-296-01、02、05，第 2 批）：`ommd -p` 的本機斜線指令直接輸出結果，不送給模型。

**行為**
- 在本機執行、結束碼 0：`/autocompact`、`/clear`、`/context`、`/cost`、`/debug`、`/goal`（不帶條件）、`/mcp`、`/new`、`/output-style`、`/recap`、`/reset`、`/stats`、`/usage`。
- `text`、`json`、`stream-json` 與 `--input-format stream-json` 都適用；`json` 類結果多一個欄位 `local_command`。
- 除 `/context`、`/mcp` 外不連線、不需要金鑰與模型。這兩個指令也不需要模型，但會先連線設定的 MCP 伺服器，因此專案指定未受信任的端點時仍會拒絕。
- `/context` 計算目前的對話，續接時是續接的那一段；輸出不含顏色控制碼。
- `/config`、`/model` 在 `-p` 改為印出「不可用」，不再送給模型。`/config` 會印出金鑰，由 D-339 處理後再開放。

**相容性**
- `-p "  /usage"`（前面有空白）改為一般訊息，會送給模型。
- `/output-style` 的錯誤說明改印在 stdout，結束碼為 0；先前為 stderr、結束碼 1。

不在本 PR：技能與自訂命令的展開（第 3 批）。

**測試**（GitHub Actions `quick_test.py`，都在 `832e537a9` 上執行；之後只有併入 main）
- `oh-my-moda-cli`：`sa318_` 30 項（run 52866051321）、`sa031_` 27 項（run 52866354615）、`sa016_` 8 項（run 52866650777）、`sa359_` 43 項（run 52866990008）、`d053_` 13 項（run 52867368344）、`d114_` 63 項（run 52867674892），全部通過
- `oh-my-moda-cli --lib`：305 項通過，3 項略過（run 52867978545）
- `oh-my-moda-agent --lib`：1457 項通過（run 52868256541）

`sa095_`、`sa100_`、`d330_`、proxy、goal 只在較早的 commit 上通過，沒有在 `832e537a9` 重跑。併入 main 之後只跑 `check` 與 module_lint，其餘測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1057 2a33168542850f10e820580048dc7f46ae46a268（pr_merge.py）
