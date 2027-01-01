**Task ID:** SA-370
**PR:** #1167 https://github.com/wusung/oh-my-moda/pull/1167
**分支：** SA-370-pr1-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788
**Head：** 0b64e42f7cc123f3168b6948ecefa760bec75513
**標題：** Anthropic Messages 協定轉換的純函式（尚未接線）
**開立：** task_pr.py 2027-01-01 06:52:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-370
**分支:** SA-370-pr1-swe-20262788

Anthropic Messages 協定支援的第 1 張：請求組成、回應解碼、模型清單分頁與錯誤判斷的純函式。**尚未接線**，設定檔仍不接受這個協定，使用者看不到任何變化。

- 只回送同一供應商、同一模型產生且有簽章的 thinking 區塊。
- 回應視為不可信：最多 1024 個內容區塊，保存的 thinking 合計最多 8 MiB，超過即回報錯誤。錯誤訊息不附回應內容。
- 串流與整份 JSON 兩種回應得到相同結果。

Commit `cb2c4d079`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-model `--lib`：225 項通過（run 53022209650）

之後併入最新 main（只解測試清單的相鄰行衝突，並加入共用的分隔行註解），由本 PR 的 CI 重新驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
