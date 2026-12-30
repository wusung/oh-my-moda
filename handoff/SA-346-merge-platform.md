**Task ID:** SA-346
**PR:** #1052 https://github.com/wusung/oh-my-moda/pull/1052
**分支：** SA-346-swe-20262699
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262699
**Head：** 6363ad7791a6c5385373686a7f8f6d2aeb7c5578
**標題：** UserPromptSubmit hook：訊息送給模型前可擋下、附加內容或命名會話
**開立：** task_pr.py 2026-12-31 02:04:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-346 第 2 批：支援 `UserPromptSubmit` hook（REQ-309）。使用者的訊息送給模型之前執行，互動模式、`-p`、stream-json 輸入、工作中排入的訊息與遠端控制都適用。

行為變更：
- hook 可以擋下訊息（`decision: "block"` 或 exit 2）、停止（`continue: false`）、附加內容（`additionalContext` 或純文字 stdout）、命名會話（`sessionTitle`）。
- 先前設定的 `UserPromptSubmit` hook 只會得到「不支援」警告，現在會實際執行。逾時或失敗預設放行；用來把關時要設 `onFailure: "block"`。
- `-p` 的訊息被擋下時，stdout 印出說明，結束碼 0，不送出請求。

與 Claude Code 的差異：`continue: false` 不保留原文；`/goal` 被擋下時不設定目標；工作中排入的技能在取出時才檢查。

測試（GitHub Actions；未註明 crate 者為 oh-my-moda-cli）：
- `sa346_` 79 項通過（run 52802965333，commit `564b05215`）。前一次在 `8f881b89e` 有 1 項失敗（run 52801771144），原因是測試預期寫錯。
- commit `cef7fd667`（只改一行測試斷言）：`d201_` 9 項（run 52804381012）、`sa348_` 60 項（run 52804677938）、`sa335_` 10 項（run 52805008969）、`--lib` 305 項（run 52806091055）、oh-my-moda-config `--lib` 1227 項（run 52805342969）、oh-my-moda-agent `--lib` 1381 項（run 52805755413）通過。`d201_` 前一次在 `564b05215` 有 1 項失敗（run 52803565483），原因是 `ommd hooks` 的事件清單斷言沒有更新。
- 較早的 commit `7ff513a82`：`d198_` 26 項（run 52786003101）、`d217_` 13 項（run 52786368468）通過。
- `input_queue` 等 bin 之外的單元測試含在 `--lib`；`src/interactive/` 的單元測試由 PR 的完整 CI 執行。

`docs/usage.md` 已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1052 8c9c0deb4baf0cf722c8309bd61bfc76f8db6fe6（pr_merge.py）
