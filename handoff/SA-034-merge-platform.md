**Task ID:** SA-034
**PR:** #1019 https://github.com/wusung/oh-my-moda/pull/1019
**分支：** SA-034-swe-20262669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-20262669
**Head：** 2268e5f5d8e4b1148126a9b949be78db2520eaa5
**標題：** 接回會話時 total_cost_usd 累計先前的花費
**開立：** task_pr.py 2026-12-30 07:02:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-034 第 2 批，REQ-034 FR-034-07、AC-034-14）

用 `--continue`／`--resume` 接回會話時，`-p` 結果的 `total_cost_usd` 與 `modelUsage` 現在包含這段會話先前的花費，與 Claude Code 相同。以前只含本次執行。

- `--max-budget-usd` 與 `usage` 仍只看本次執行。
- 子代理、自動壓縮、權限分類器與互動模式的回合也計入。
- `--fork-session` 的新會話沿用原會話的花費；之後兩邊各自累計。

## 做法

每次收到回應，就在會話紀錄檔加一行 `request_usage`，只含模型名稱與用量；接回時讀回加總。不使用既有的 `assistant` 行，因為那裡沒有模型名稱，也沒有子代理等請求。

這種行不是對話內容，不會送給模型，舊版 ommd 會略過。`/usage` 與狀態列的計算不變。

## 行為變更（需列入 v0.12.0 changelog）

- 接回會話時 `total_cost_usd` 是整段會話的累計。
- 會話紀錄檔（`*.messages.jsonl`）多了 `"type":"request_usage"` 的行，自行解析的程式請略過不認得的 `type`。

## 限制

- 先前的花費以現在的單價計算。
- 舊版建立的紀錄沒有 `request_usage`，那部分不計入。
- 分支沿用花費是 ommd 的決定，規格沒有寫，也沒有在 Claude Code 實測。
- stream-json 多輪（AC-034-07）等 SA-031 第 2 批。

## 測試（GitHub Actions）

- 單元測試：逐行加總、損毀的行、分支複製、上限不看先前的花費。
- 端到端 `sa034_`：連續接回、超過上限、分支、新會話、子代理與互動模式的回合。
- 既有測試：`fork_session`、`resume`、`d124_`、`d316_`、`d217_`、`sa347_`、`sa110_`、`d202_`、`d243_`、`sa100_`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1019 949cbd2686c273b153d2ff37ceb20d99b411fd4e（pr_merge.py）
