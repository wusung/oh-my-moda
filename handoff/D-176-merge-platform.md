**Task ID:** D-176
**PR:** #1003 https://github.com/wusung/oh-my-moda/pull/1003
**分支：** D-176-swe-20262632
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-176-swe-20262632
**Head：** bdf2226e06c7dd896364c9a89b6ec7f5f16cc8e0
**標題：** 計畫核准畫面按一次 Ctrl+C 或 Esc 就中斷回合
**開立：** task_pr.py 2026-12-30 03:32:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-176）

計畫核准畫面（`ExitPlanMode`）等待選擇或輸入意見時，按一次 Ctrl+C 或 Esc 就中斷這一回合，仍留在計畫模式。

- 之前 Ctrl+C 要等讀完一行才生效；選單中單獨按 Esc 要再按一個鍵才有反應，取消後還會接著詢問意見。
- 送給模型的意見不再含控制字元與貼上標記；方向鍵不會混入內容。

## 實作

- 詢問移到 `spawn_blocking` 執行，回合的中斷監看才能同時運作。
- 選單讀鍵改有時限，單獨的 Esc 立即生效；取消時回報 Esc 並等回合中斷，不當成 keep-planning。
- `EnterWorktree`、`ExitWorktree` 沒有自己的詢問，不需修改。

## 測試（GitHub Actions）

- ui 單元測試：`select_menu`、`stdin_gate`
- cli 整合測試（PTY）：`d176_`、`d149_`、`d163_`、`d218_`、`sa203_`

以上全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1003 6c9fc737604aa041d6e908302ad9a46ab5284a7f（pr_merge.py）
