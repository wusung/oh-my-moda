**Task ID:** D-336
**PR:** #1053 https://github.com/wusung/oh-my-moda/pull/1053
**分支：** D-336-swe-20262715
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-336-swe-20262715
**Head：** 050762def53d40536d5723b6d5afb4b85fc325a5
**標題：** 系統提示與工具說明：減少模型呼叫次數
**開立：** task_pr.py 2026-12-31 04:18:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-336：參考 Claude Code 的提示，改寫系統提示與內建工具說明，減少模型呼叫次數。文字定稿為 `oh-my-moda/docs/requirements/sa/D-336-prompt-text.md`。

**系統提示**
- 新增「Working on a task」：資訊足夠就動手、不重做已確定的事、如實回報結果。
- 工具區段依主對話與子代理分開；鼓勵把互不相依的工具呼叫放在同一次回應。
- Git 區段：提交前的三個檢查指令一次送出；使用者要求時才 commit 或 push。使用者明確要求 force push 時，改為先警告會覆寫的內容，不再一律拒絕。
- 移除提示中的 `REQ-…` 編號，子代理的附加說明改為英文。

**工具說明**
- `bash`：依背景命令是否可用，說明超過時間上限後會移入背景或被停止。
- `read`、`edit`、`write`：鼓勵一次讀完需要的部分，不必為了確認修改而重讀。
- `todowrite`、`Agent`、計畫模式、worktree 等：寫明何時該用、何時不該用。

工具的參數與執行行為都沒有改變。`run_in_background` 的說明由 D-337 處理。

`docs/notes/model-call-stat.py` 用來比較修改前後的呼叫效率。成效要在部署後以同一個模型、同一批任務量測，本 PR 沒有成效數據。

測試（GitHub Actions）：
- commit `723c1ed82`：oh-my-moda-agent `--lib` 1480 項（run 52828031607）、`test_plan_mode` 3 項（run 52828515061）、`sa313_` 15 項（run 52828856056）、`d225_` 1 項（run 52829262797）、oh-my-moda-cli `d217_` 13 項（run 52829703151）通過。
- commit `11c2f5b3e`：oh-my-moda-cli `sa351_` 13 項通過（run 52822805912）。
- commit `213a7957e` 的 agent `--lib` 有 2 項失敗（run 52819626019），是比對舊文字的測試，已在 `11c2f5b3e` 修正。
- 更新的驗收腳本（`D-050.sh`、`D-085.sh`、`SA-095.sh`、`SA-251.sh`、`SA-253.sh`）沒有實跑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
