**Task ID:** D-306
**PR:** #977 https://github.com/wusung/oh-my-moda/pull/977
**分支：** D-306-swe-20262618
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-306-swe-20262618
**Head：** 2c35d24e4c88f9a36534bae0e7e2103cf50f002f
**標題：** 修正 3 個不穩定的測試
**開立：** task_pr.py 2026-12-29 19:06:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正 3 個不穩定的測試（會因執行環境或機器忙碌誤報失敗，與產品行為無關）。只改測試，不改產品碼。

1. `doctor` 讀到本機真實設定：隔離 HOME 與 XDG_*，新增 `doctor_ignores_the_real_home`。
2. CPU 時間測試只取最後一次：改為最多量 10 次、保留最短時間，記憶體峰值取各次最大值。
3. 還沒印出結束列就擷取畫面：新增 `ask_done` 等 ` · done `，d213_markdown 全改用 `ask_done`。

額外範圍（擋兩個 PR 的不穩定測試）：
- 範圍 D：req285_ac08 兩次 Ctrl+C 之間等 `Press Ctrl-C again to exit`。
- 範圍 E：d151_ac299_14 展開值改為不會與隨機暫存目錄重複的字串。
- 範圍 F：d151 互動測試等 MCP 伺服器在背景啟動完成。

測試結果：
- doctor：run 52505671142，11 passed（QUICK PASS）
- req285_：run 52502878188，33 passed（QUICK PASS）
- d151_：run 52503662317，24 passed（QUICK PASS）
- d213_：未執行，待 PR CI（`d194_expansion_limits` 不在 `tests/it` 內）

`d194_expansion_limits` 由 PR 的完整 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
