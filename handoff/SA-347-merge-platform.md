**Task ID:** SA-347
**PR:** #1054 https://github.com/wusung/oh-my-moda/pull/1054
**分支：** SA-347-swe-20262713
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262713
**Head：** a2ca935bfb8512fd5da31100b8fb8faf204e534d
**標題：** 壓縮後附回檔案、技能、待辦與背景工作
**開立：** task_pr.py 2026-12-31 04:30:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-347 批次 5a（REQ-310 FR-310-18～20）：壓縮對話之後，附回壓縮前正在使用的狀態，模型不必重新摸索，也不會重複啟動背景工作。

**行為**
- 手動 `/compact` 與自動壓縮都適用。摘要寫入成功後，附上：
  - 最近成功讀取或修改的檔案，最多 5 個，只列路徑。
  - 已載入的技能內文，每個最多約 5,000 token，合計最多約 25,000 token 或視窗的五分之一。內嵌命令不重新執行。
  - 未完成的待辦、最新的計畫檔路徑。
  - 仍在執行的背景命令與子代理。
- 附上的內容寫入會話紀錄，`-c` 恢復後仍在，而且只有一份。沒有任何狀態時不附。

**不在這個 PR**：子代理的自動壓縮（5b）、摘要的備援模型（5c）、`PreCompact` 與 `SessionStart` hook。

測試（GitHub Actions）：
- commit `fe78a1ddd`：oh-my-moda-agent `--lib` 1458 項通過，其中附回內容 8 項。
- commit `4ecd5e617`：oh-my-moda-cli `sa347_` 71 項，連續兩次通過（run 52829348119、52829829269）。前一次失敗（run 52828171870）是測試取錯請求，產品碼沒有改。
- 之後只改文件，並併入 main。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1054 a73e260e52215617f402cb4e758ae44b205ef1ce（pr_merge.py）
