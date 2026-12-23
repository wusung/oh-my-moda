**Task ID:** D-163
**PR:** #661 https://github.com/wusung/oh-my-moda/pull/661
**分支：** D-163-swe-20262273
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-163-swe-20262273
**Head：** 238c69f0ee48ba763976010768fd4dba6e65bb37
**標題：** D-163: 工具等待使用者輸入時暫停轉圈動畫
**開立：** task_pr.py 2026-12-23 06:14:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
工具執行期間的轉圈動畫每 100 ms 清掉游標所在行。工具等待使用者輸入時，提示行與輸入中的文字會被蓋掉，例如 ExitPlanMode 選 `keep-planning` 後看不到 `Tell the model what to change`。

## 做法
- 新增 `oh_my_moda_ui::progress_line`：動畫的「檢查提示＋輸出」與提示的「宣告等待＋清掉動畫」用同一個鎖，沒有競態。鎖不跨等待輸入，也不跨 `await`。
- 動畫停止或被中斷時，只清掉自己畫出的那一行。
- 提示結束 100 ms 後動畫恢復；秒數照舊包含等待時間。
- 所有工具內的詢問都經過同一個 `Prompt`，個別工具不需修改。

## 測試
- 新增 `d163_prompt_spinner`（tmux 還原畫面後判定，固定底部區與逐行輸出各跑一次）：修正前 5 項失敗，修正後 7 項通過。沒有 tmux 的環境會略過。
- `cargo check --workspace --tests` 通過；`cargo test --workspace` 2341 passed、1 failed。失敗的是已知偶發 `second_sigint_ends_process_and_kills_interrupt_hook`，單獨重跑 3 次都通過。
- `module_lint` 通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** 等補修一輪（D-114 合入後，d163_prompt_spinner 測試缺 OMMD_TRUST_WORKSPACE=1，而 CI 沒有 tmux 會略過）；解除條件：併入 main、本機 tmux 測試通過並重推後，由 lead 移除本行
