**Task ID:** D-156
**PR:** #648 https://github.com/wusung/oh-my-moda/pull/648
**分支：** D-156-swe-20262258
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-156-swe-20262258
**Head：** 4f7e57fa9119a814a40840e0859aac9b7e6cf1d7
**標題：** D-156: 第二次 Ctrl+C 一律以 SIGINT 結束
**開立：** task_pr.py 2026-12-23 03:19:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
`ommd -p` 執行 Interrupt hook 時再按一次 Ctrl+C，有時會以結束碼 1 離開，而不是被 SIGINT 結束。`second_sigint_ends_process_and_kills_interrupt_hook` 因此讓不相關的 PR 失敗。

## 成因
屬產品問題，與負載無關：
- **啟動時 SIGINT 已被忽略**（這次的偶發失敗）：非互動 shell 的 `cmd &` 會讓子程序繼承忽略 SIGINT。`ommd` 還原成原處置再 `raise`，沒有作用。已查到執行紀錄的三次失敗（D-094、SA-313、D-113）都是以 `cargo test … &` 並行執行。
- **清理 turn 時到達的訊號**：被第二次安裝處理函式時清掉。
- **hook 剛完成時到達的訊號**：沒有人取出。

## 修正
- 訊號從 turn 開始接管到 hook 結束，中間不還原；還原後再檢查一次未取出的訊號。
- 重送訊號時，若處置是忽略，先改回預設。
- SIGTERM 比照處理。hook 子程序樹仍先終止，行程才結束。

## 不變的行為
- 第一次 Ctrl+C 的流程與結束碼、提示列上的 Ctrl+C、正常完成的回合。
- 中斷流程開始前的重複訊號仍算一次，因為 `timeout` 會對行程與群組各送一次。

## 測試
- 新增的測試在固定位置送訊號，不依賴負載。啟動時已忽略 SIGINT／SIGTERM、清理期間、hook 完成時這幾項，修正前失敗，修正後通過。
- 原測試同時 8 份執行：前景 100 次、以 `&` 啟動 100 次，都是 0 失敗。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：2262 passed、0 failed、3 ignored。

## 已知 lint 失敗
`module_lint` 只有一項既有違規：`agent/src/loop_.rs` 超過基準，main 也有，由 MAIN-CI-fail-76e62cc69c36 修正中。本 PR 沒有改到該檔。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
