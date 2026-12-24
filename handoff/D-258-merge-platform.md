**Task ID:** D-258
**PR:** #765 https://github.com/wusung/oh-my-moda/pull/765
**分支：** D-258-swe-20262378
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-258-swe-20262378
**Head：** 595c2bd2c41a14064a83ca39af389c08dd50d8ee
**標題：** D-258: 輸入金鑰的提示出現前先關閉終端回顯
**開立：** task_pr.py 2026-12-24 12:29:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`/login`、`ommd auth login`、`ommd setup-token` 改用同一份 `oh_my_moda_ui::secret_prompt`：確認終端已不回顯之後才能印出提示，所以金鑰不會再顯示在畫面上（REQ-221 NFR-221-01）。

**修正**
- 選擇提供者時就關閉回顯，選擇與金鑰一次貼上也不顯示；無效的選擇不會印出來。
- 沒有成功儲存就結束時，丟棄還沒讀的輸入。以前 `/login` 會把金鑰當成下一則訊息送往模型端點，`auth login` 會留給 shell。
- `/login` 時按 Ctrl+C 只取消登入。以前會結束整個會話，並讓終端停在不回顯。
- 移除 bracketed paste 標記。以前 `/login` 會把標記存進金鑰。
- 無法確認回顯已關閉時不讀取，提示改由 stdin 提供。
- Windows 改用 crossterm raw mode（沿用 D-040）。

**行為變更**
- `/login`、`setup-token` 新增 5 分鐘逾時；`auth login` 的 5 分鐘改為選擇與金鑰合計。
- `setup-token` 按 Ctrl+C 的結束碼為 130。
- `auth login` 在儲存成功之後才印「已登入」。

**測試**
- 新增 `d258_secret_echo`（20 項，真實 PTY）與單元測試。以暫停終端輸出的方式檢查先後順序，不靠時間差；在 main 上 18 項失敗。
- `ac25_login_during_a_session_blocks_the_next_request` 連續 30 次通過。既有測試的斷言沒有修改。
- PM 與 rel-pm 的探針各情境 20 次：不顯示、不外送、不殘留。

Windows 只做了編譯檢查與讀碼，沒有實測；macOS 沒有測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #765 ab4523808d96d135a6c1f1e6c32b561648d15f70（pr_merge.py）
