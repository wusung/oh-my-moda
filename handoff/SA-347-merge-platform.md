**Task ID:** SA-347
**PR:** #980 https://github.com/wusung/oh-my-moda/pull/980
**分支：** SA-347-swe-20262622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262622
**Head：** 70af98b77b221436f636ab17ac9ab98f509da176
**標題：** 壓縮期間顯示進度、可排隊，按 Esc 還原輸入
**開立：** task_pr.py 2026-12-29 23:13:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式壓縮對話時（`/compact` 與自動壓縮）的畫面與中斷行為（REQ-310 FR-310-25、FR-310-26；批次 4）。

- 壓縮期間進度列顯示 `Compacting conversation…`，可以繼續輸入，送出的訊息會排隊。
- `/compact` 按 Esc 或 Ctrl+C 中止後，原本的命令放回輸入列。
- 回合開始的自動壓縮中止後，剛送出的訊息放回輸入列，不寫入會話紀錄；已輸入其他文字、有排隊訊息，或沒有固定輸入區時，改為保留在紀錄中，不會遺失。
- 回合中途的壓縮中止，行為與一般中斷相同。
- 尚未包含：以 Ctrl+O 查看摘要全文。

測試：cli 的 `sa347_` 62 項、`d217_` 13、`d198_` 26、`sa210_` 26、`sa118_` 10，單元測試 `restore_input` 3、`turn_status` 9、`live_turn` 9，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #980 ac0f29f587dba61652d8794d0b7362502244f8cd（pr_merge.py）
