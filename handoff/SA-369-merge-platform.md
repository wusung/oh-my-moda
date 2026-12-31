**Task ID:** SA-369
**PR:** #1143 https://github.com/wusung/oh-my-moda/pull/1143
**分支：** SA-369-prA-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-369-prA-swe-20262775
**Head：** a08768bbef360f7fc0bc020fb90eddef0884ceb9
**標題：** 內建供應商型錄：資料、載入與授權
**開立：** task_pr.py 2027-01-01 05:59:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-369
**分支:** SA-369-prA-swe-20262775

內建供應商型錄（REQ-325）的第一個 PR：資料、載入與授權。登入、連線與價格在後續 PR。

- `scripts/py/provider_catalog.py`：`fetch` 取得 models.dev 快照，`build` 離線產生 `catalog.jsonl`，同樣輸入的結果逐位元相同；網址主機須在核准清單內。
- 快照壓縮後內嵌於執行檔，第一次使用時才解析，一般對話不會讀取。
- `ommd doctor` 顯示資料日期與來源；`ommd doctor --licenses` 印出 MIT 授權全文。

執行檔增加的大小與首次載入時間尚未量測。

Commit `a08768bbe`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1331 項通過（run 53020008902）
- oh-my-moda-cli `sa369_`：2 項通過（run 53020980142）
- oh-my-moda-cli `doctor`：14 項通過（run 53025009100）
- oh-my-moda-cli `sa403_`：16 項通過（run 53027953410）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
